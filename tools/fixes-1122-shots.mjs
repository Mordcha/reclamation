// Scrollbar and new-project photo evidence. Fixtures live only in this tool.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';

const require = createRequire('/tmp/p1shot/package.json');
const puppeteer = require('puppeteer-core');

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ui = path.join(root, 'ui');
const outDir = path.join(root, 'evidence/fixes-1122');
const photoDir = '/tmp/fixes-1122-photos';
fs.mkdirSync(outDir, { recursive: true });
fs.mkdirSync(photoDir, { recursive: true });
execFileSync('python3', ['-'], {
  input: `
from PIL import Image, ImageDraw
img = Image.new('RGB', (960, 540), (220, 232, 238))
d = ImageDraw.Draw(img)
d.rectangle([0, 0, 960, 280], fill=(124, 168, 196))
d.polygon([(0, 280), (180, 140), (360, 260), (520, 90), (760, 250), (960, 160), (960, 540), (0, 540)], fill=(90, 122, 78))
d.rectangle([0, 360, 960, 540], fill=(168, 186, 112))
d.ellipse([140, 390, 220, 470], fill=(70, 110, 64))
d.ellipse([400, 370, 520, 500], fill=(62, 102, 58))
d.ellipse([700, 400, 820, 520], fill=(78, 118, 70))
img.save(${JSON.stringify(path.join(photoDir, 'meadow.jpg'))}, quality=90)
`,
});

function proj() {
  return {
    eid: 'cedar',
    name: 'Cedar draw',
    site: '',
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
    location_text: '',
    land_manager: '',
    bond: { holder: '', type: '', amount: '', posted: '' },
    fill: ['Add the location', 'Add the land manager', 'Add the permit date', 'Add the bond details', 'Add key dates'],
    mark_done: false,
    approvals: [],
    people: [],
    notes: [],
    groups: [],
    before: null,
    after: null,
  };
}

function fixture() {
  return {
    state: 'default',
    screen: {
      version: '0.1.0',
      sync: { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' },
      storage: 'Under 1 KB on this device',
      projects: [proj()],
      needs: [],
      coming: { overdue: [], week: [], later: [] },
      photo_cards: [],
    },
  };
}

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
    if (!fs.existsSync(file)) { res.writeHead(404); res.end('missing'); return; }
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
  executablePath: '/usr/local/bin/google-chrome',
  headless: false,
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--font-render-hinting=none', '--disable-features=OverlayScrollbar'],
});

async function open(width, height, hash) {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument((fx) => { window.__reclamationFixture = fx; }, fixture());
  await page.goto(`http://127.0.0.1:${port}/index.html${hash}`, { waitUntil: 'networkidle0' });
  await page.evaluate(() => document.fonts.ready);
  return page;
}

async function shot(page, name) {
  await page.screenshot({ path: path.join(outDir, name) });
  console.log('shot', name);
}

for (const [w, h, suffix] of [[1440, 900, ''], [1280, 800, '-w1280']]) {
  const page = await open(w, h, '#project/cedar');
  await page.waitForSelector('.page-main');
  await page.evaluate(() => window.scrollTo(0, 80));
  const bar = await page.evaluate(() => {
    const html = document.documentElement;
    const style = getComputedStyle(html);
    return { scroll: html.scrollHeight > html.clientHeight, color: style.scrollbarColor };
  });
  if (!bar.scroll) throw new Error('page does not scroll at ' + w);
  await shot(page, `scrollbar${suffix}.png`);
  await page.close();

  const empty = await open(w, h, '#new');
  await empty.waitForSelector('.sheet');
  const emptyText = await empty.evaluate(() => document.querySelector('.sheet').innerText);
  if (!emptyText.includes('Choose photo') || emptyText.includes('Change photo')) {
    throw new Error('empty sheet: ' + emptyText);
  }
  await shot(empty, `new-project${suffix}.png`);

  await empty.click('.sheet [data-act="pick"]');
  await empty.waitForFunction(() => {
    const text = document.body.innerText;
    return text.includes('Change photo') && text.includes('meadow.jpg') && text.includes('Location found in the photo.') && text.includes('The location is read from the photo if it has one.');
  });
  await empty.waitForFunction(() => {
    const image = document.querySelector('.sheet image');
    const box = image && image.getBoundingClientRect();
    return box && box.height > 40;
  });
  await shot(empty, `new-project-photo${suffix}.png`);
  await empty.close();
}

await browser.close();
server.close();
