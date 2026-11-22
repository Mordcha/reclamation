// Extra phase-1 states for Face. Fixtures stay in this tool. Nothing here is shipped.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';

const require = createRequire('/tmp/face-audit/package.json');
const puppeteer = require('puppeteer-core');

const root = '/workspace/claim/spike-audit';
const ui = path.join(root, 'ui');
const outDir = '/tmp/face-audit/out4';
const photoDir = '/tmp/face-audit/photos';
fs.mkdirSync(outDir, { recursive: true });
fs.mkdirSync(photoDir, { recursive: true });

const made = JSON.parse(execFileSync('python3', ['-c', `
from PIL import Image, ImageDraw
import hashlib, json, os, sqlite3, base64
photo = ${JSON.stringify(photoDir)}
os.makedirs(photo, exist_ok=True)
def jpeg(name, sky, ground, pad):
    im = Image.new('RGB', (800, 450), sky)
    d = ImageDraw.Draw(im)
    d.polygon([(0, 180), (220, 120), (460, 170), (800, 110), (800, 450), (0, 450)], fill=ground)
    d.rectangle(pad, fill=(150, 120, 80))
    path = os.path.join(photo, name)
    im.save(path, 'JPEG', quality=80)
    data = open(path, 'rb').read()
    sha = hashlib.sha256(data).hexdigest()
    for suffix in ('.jpg', '.thumb.jpg'):
        open(os.path.join(photo, sha + suffix), 'wb').write(data)
    os.remove(path)
    return sha
before = jpeg('before.jpg', (214, 196, 160), (150, 130, 96), (120, 300, 460, 380))
after = jpeg('after.jpg', (186, 206, 170), (96, 130, 78), (180, 260, 520, 360))
db = sqlite3.connect(${JSON.stringify(path.join(root, 'fixtures/usgs-topo-sample.mbtiles'))})
tiles = {}
for col, tms, blob in db.execute('select tile_column, tile_row, tile_data from tiles where zoom_level=13'):
    y = (1 << 13) - 1 - tms
    tiles[f'13/{col}/{y}'] = {'b64': base64.b64encode(blob).decode('ascii'), 'mime': 'image/jpeg'}
print(json.dumps({'before': before, 'after': after, 'tiles': tiles}))
`], { maxBuffer: 32 * 1024 * 1024 }));

function proj(over) {
  return Object.assign({
    eid: 'cedar',
    name: 'Cedar draw',
    site: 'Bench 2',
    phase: 0,
    phase_name: 'Planning',
    status: 'ok',
    next: 'Next study due',
    when: '',
    left: '',
    updated: 'Updated: Sat, Nov 21',
    hero_sha: null,
    scene: 0,
    green: false,
    lat: null,
    lon: null,
    land_manager: '',
    bond: { holder: '', type: '', amount: '', posted: '' },
    fill: ['Add the location', 'Add the land manager', 'Add the permit date', 'Add the bond details', 'Add key dates'],
    approvals: [],
    people: [],
    notes: [],
    groups: [],
    before: null,
    after: null,
  }, over);
}

function screen(list) {
  return {
    version: '0.1.0',
    sync: { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' },
    storage: 'Under 1 KB on this device',
    projects: list,
    needs: [],
    coming: { overdue: [], week: [], later: [] },
    photo_cards: [],
  };
}

const photoProject = proj({
  eid: 'cedar',
  name: 'Cedar draw',
  site: 'Bench 2',
  phase: 4,
  phase_name: 'Early cleanup',
  status: 'ok',
  next: 'Weed and erosion check',
  when: '',
  hero_sha: made.before,
  green: true,
  groups: [{
    phase_name: 'Early cleanup',
    label: 'This phase',
    photos: [
      { eid: 'ph1', sha: made.before, when: 'Sat, Nov 21', caption: '' },
      { eid: 'ph2', sha: made.after, when: 'Sat, Nov 21', caption: 'After the rain' },
    ],
  }],
  before: { sha: made.before, when: 'Sat, Nov 21' },
  after: { sha: made.after, when: 'Sat, Nov 21' },
});

const mapProject = proj({
  eid: 'mesa',
  name: 'Sample mesa',
  site: 'Sample area',
  lat: 39.32,
  lon: -110.02,
  fill: ['Add the land manager', 'Add key dates'],
});

const formProject = proj({ eid: 'forms', name: 'Open wash', site: '' });
const emptyTimeline = proj({ eid: 'empty-photos', name: 'Open wash', site: 'North slope' });
const newProject = proj({ eid: 'new', name: 'Cedar draw', site: '', phase: 0, phase_name: 'Planning' });
const searchProjects = [
  proj({ eid: '1', name: 'Cedar draw', site: 'Bench 2' }),
  proj({ eid: '2', name: 'Sample mesa', site: 'Sample area' }),
];

function mime(file) {
  if (file.endsWith('.html')) return 'text/html';
  if (file.endsWith('.css')) return 'text/css';
  if (file.endsWith('.js')) return 'text/javascript';
  if (file.endsWith('.woff2')) return 'font/woff2';
  if (file.endsWith('.jpg')) return 'image/jpeg';
  return 'application/octet-stream';
}

const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
  if (url.startsWith('/photos/')) {
    const file = path.join(photoDir, path.basename(url));
    if (!fs.existsSync(file)) { res.writeHead(404); res.end('missing photo'); return; }
    res.writeHead(200, { 'content-type': 'image/jpeg' });
    fs.createReadStream(file).pipe(res);
    return;
  }
  const rel = url === '/' ? '/index.html' : url;
  const file = path.join(ui, path.normalize(rel));
  if (!file.startsWith(ui) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404); res.end('missing'); return;
  }
  res.writeHead(200, { 'content-type': mime(file) });
  fs.createReadStream(file).pipe(res);
});

await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const port = server.address().port;
const browser = await puppeteer.launch({
  executablePath: '/usr/bin/google-chrome',
  headless: 'new',
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--font-render-hinting=none'],
});

async function open(width, height, hash, fixture, tiles) {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument((fx, tileMap) => {
    window.__reclamationFixture = fx;
    if (tileMap) window.__reclamationTiles = tileMap;
  }, fixture, tiles || null);
  await page.goto(`http://127.0.0.1:${port}/index.html${hash}`, { waitUntil: 'networkidle0' });
  await page.evaluate(() => document.fonts.ready);
  return page;
}

const results = []; const AUDIT = fs.readFileSync('/tmp/face-audit/audit2.js','utf8');
async function save(page, name) {
  const r = await page.evaluate(AUDIT); r.name = name; results.push(r);
  await page.screenshot({ path: path.join(outDir, name.replace('.png','-full.png')), fullPage: true });
  const file = path.join(outDir, name);
  await page.screenshot({ path: file, fullPage: false });
  const box = await page.evaluate(() => ({ w: window.innerWidth, h: window.innerHeight }));
  console.log('shot', name, box.w + 'x' + box.h);
  await page.close();
}

async function openForm(page, prompt, title) {
  await page.waitForSelector(`[data-prompt="${prompt}"]`);
  await page.evaluate((which) => {
    const btn = document.querySelector(`[data-prompt="${which}"]`);
    const details = btn.closest('details');
    if (details) details.open = true;
    btn.click();
  }, prompt);
  await page.waitForFunction((expected) => {
    const h = document.querySelector('.sheet h2');
    return h && h.textContent.trim() === expected;
  }, {}, title);
}

for (const [w, h, suffix] of [[1440, 900, ''], [1280, 800, '-w1280']]) {
  const mapPage = await open(w, h, '#project/mesa', { state: 'default', screen: screen([mapProject]) }, made.tiles);
  await mapPage.waitForSelector('.map canvas');
  await mapPage.waitForFunction(() => {
    const cap = document.querySelector('.map-cap');
    return cap && cap.textContent.includes('Map: U.S. Geological Survey') && cap.textContent.includes('Tap the map');
  });
  await mapPage.evaluate(() => document.querySelector('.mapc').scrollIntoView({ block: 'center' }));
  await save(mapPage, `extra-map-tiles${suffix}.png`);

  const photoPage = await open(w, h, '#project/cedar', { state: 'default', screen: screen([photoProject]) }, null);
  await photoPage.waitForFunction(() => document.body.innerText.includes('No date yet'));
  await save(photoPage, `extra-photo-project${suffix}.png`);

  const emptyPage = await open(w, h, '#project/empty-photos', { state: 'default', screen: screen([emptyTimeline]) }, null);
  await emptyPage.waitForSelector('.timeline p');
  await emptyPage.evaluate(() => document.querySelector('.timeline').scrollIntoView({ block: 'start' }));
  await save(emptyPage, `extra-timeline-empty${suffix}.png`);

  const fresh = await open(w, h, '#project/new', { state: 'default', screen: screen([newProject]) }, null);
  await fresh.waitForFunction(() => document.body.innerText.includes('No date yet'));
  await save(fresh, `extra-new-project${suffix}.png`);

  const home = await open(w, h, '#home', { state: 'default', screen: screen([newProject]) }, null);
  await home.waitForFunction(() => document.body.innerText.includes('No date yet') && !document.body.innerText.includes('On track'));
  await save(home, `extra-home-nodate${suffix}.png`);

  const forms = [
    ['approval', 'Approval', 'extra-form-approval'],
    ['bond', 'Cleanup bond', 'extra-form-bond'],
    ['person', 'Person or machine', 'extra-form-people'],
    ['location', 'Location', 'extra-form-location'],
    ['land', 'Land manager', 'extra-form-landmanager'],
    ['dates', 'Key date', 'extra-form-keydates'],
  ];
  for (const [prompt, title, file] of forms) {
    const page = await open(w, h, '#project/forms', { state: 'default', screen: screen([formProject]) }, null);
    await openForm(page, prompt, title);
    await save(page, `${file}${suffix}.png`);
  }

  const namePage = await open(w, h, '#new', { state: 'default', screen: screen([newProject]) }, null);
  await namePage.waitForSelector('.sheet');
  await namePage.click('[data-act="create"]');
  await namePage.waitForFunction(() => document.body.innerText.includes('Type a name.'));
  await save(namePage, `extra-form-errors-name${suffix}.png`);

  const wherePage = await open(w, h, '#project/forms', { state: 'default', screen: screen([formProject]) }, null);
  await openForm(wherePage, 'location', 'Location');
  await wherePage.evaluate(() => {
    const el = document.querySelector('[data-field="where"]');
    el.value = 'north of town';
  });
  await wherePage.click('[data-act="save"]');
  await wherePage.waitForFunction(() => {
    const el = document.querySelector('[data-field="where"]');
    const err = document.querySelector('[data-sheet-error]');
    return el && el.value === 'north of town' && err && err.textContent.includes('latitude');
  });
  await save(wherePage, `extra-form-errors-location${suffix}.png`);

  const datePage = await open(w, h, '#project/forms', { state: 'default', screen: screen([formProject]) }, null);
  await openForm(datePage, 'dates', 'Key date');
  await datePage.evaluate(() => {
    document.querySelector('[data-field="title"]').value = 'Next study';
    document.querySelector('[data-field="date"]').value = 'tomorrow';
  });
  await datePage.click('[data-act="save"]');
  await datePage.waitForFunction(() => {
    const date = document.querySelector('[data-field="date"]');
    const err = document.querySelector('[data-sheet-error]');
    return date && date.value === 'tomorrow' && err && err.textContent.includes('2026-12-14');
  });
  await save(datePage, `extra-form-errors-date${suffix}.png`);

  const sp = await open(w, h, '#home', { state: 'default', screen: screen(searchProjects) }, null);
  await sp.waitForSelector('.tile');
  await sp.click('.search input', { clickCount: 3 });
  await sp.type('.search input', 'zzzz');
  await sp.waitForFunction(() => document.body.innerText.includes('No projects match'));
  await save(sp, `face-search-empty${suffix}.png`);
  const np = await open(w, h, '#project/forms', { state: 'default', screen: screen([formProject]) }, null);
  await openForm(np, 'note', 'Add a note');
  await save(np, `face-form-notes${suffix}.png`);
  for (const [prompt, title, nm, txt] of [['note','Add a note','note','Write a note.'],['person','Person or machine','person','Type a role or a name.'],['approval','Approval','approval','Type the approval name.']]) {
    const ep = await open(w, h, '#project/forms', { state: 'default', screen: screen([formProject]) }, null);
    await openForm(ep, prompt, title);
    await ep.click('[data-act="save"]');
    await ep.waitForFunction((t) => document.body.innerText.includes(t), {}, txt);
    await save(ep, `face-form-errors-${nm}${suffix}.png`);
  }
  const hp = await open(w, h, '#home', { state: 'default', screen: screen([photoProject, mapProject]) }, null);
  await hp.waitForSelector('.tile');
  await save(hp, `face-home-photo-tile${suffix}.png`);
  const ph = await open(w, h, '#photos', { state: 'default', screen: Object.assign(screen([photoProject]), { photo_cards: [{ project_eid: 'cedar', name: 'Cedar draw', sha: made.before, when: 'Sat, Nov 21', scene: 0, green: true }] }) }, null);
  await ph.waitForSelector('h1');
  await save(ph, `face-photos-real${suffix}.png`);
}

await browser.close(); fs.writeFileSync(outDir+'/audit-extra.json', JSON.stringify(results,null,1));
server.close();
console.log('photos', made.before, made.after);
