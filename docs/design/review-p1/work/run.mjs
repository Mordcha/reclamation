// Renders the phase 1 screens against Face's locked shots.
// The fixture lives only in this tool. The app itself has no sample projects.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const require = createRequire('/tmp/face-audit/package.json');
const puppeteer = require('puppeteer-core');

const root = '/workspace/claim/spike-audit';
const ui = path.join(root, 'ui');
const shots = path.join(root, 'design/face-v1/shots');
const outDir = '/tmp/face-audit/out';
fs.mkdirSync(outDir, { recursive: true });

const PHASES = ['Planning', 'Getting approvals', 'Building', 'Running', 'Early cleanup', 'Closing earthwork', 'Final reseeding', 'Watching regrowth', 'Bond release'];

function proj(over) {
  const phase = over.phase ?? 0;
  return Object.assign({
    eid: '1',
    name: 'Project name 1',
    site: 'Site 1',
    phase,
    phase_name: PHASES[phase],
    status: 'ok',
    next: 'Next study due',
    when: 'Due date',
    left: 'Time until due',
    updated: 'Updated: Last updated date',
    hero_sha: null,
    scene: 0,
    green: phase >= 4,
    lat: null,
    lon: null,
    land_manager: '',
    bond: { holder: '', type: '', amount: '', posted: '' },
    fill: ['Add the land manager', 'Add key dates'],
    next_todo: null,
    approvals: [],
    people: [],
    notes: [],
    groups: [],
    before: null,
    after: null,
  }, over, { green: (over.phase ?? 0) >= 4, phase_name: PHASES[over.phase ?? 0] });
}

const projects = [
  proj({ eid: '1', name: 'Project name 1', site: 'Site 1', phase: 1, status: 'soon', next: 'Approval needed by', when: 'Due date', left: 'Time until due', scene: 0 }),
  proj({ eid: '2', name: 'Project name 2', site: 'Site 2', phase: 4, status: 'late', next: 'Weed and erosion check', when: 'Check date', left: 'Days overdue', scene: 1 }),
  proj({ eid: '3', name: 'Project name 3', site: 'Site 3', phase: 7, status: 'ok', next: 'Next monitoring visit', when: 'Visit date', left: 'Time until visit', scene: 2 }),
  proj({ eid: '4', name: 'Project name 4', site: 'Site 4', phase: 0, status: 'ok', next: 'Next study due', when: 'Due date', left: 'Time until due', scene: 3 }),
];

const item = projects[1];
item.approvals = [{ eid: 'a', title: 'Approval name', issuer: 'Who issues it', status: 'Due soon', kind: 'soon', needed_by: 'Date needed' }];
item.bond = { holder: 'Who holds the bond', type: 'Bond type', amount: '', posted: 'Date posted' };
item.bond_word = 'Waiting';
item.bond_kind = 'info';
item.people = [{ eid: 'pe', role: 'Role', name: 'Name' }];
item.notes = [{ eid: 'n', title: 'Note title', when: 'Note date', body: '' }];
item.groups = [
  {
    phase_name: 'Early cleanup',
    label: 'This phase',
    photos: [1, 2, 3].map((scene, i) => ({ eid: 't' + i, scene, green: true, when: 'Photo date', caption: '' })),
  },
  {
    phase_name: 'Running',
    label: 'Earlier',
    photos: [2, 3, 4].map((scene, i) => ({ eid: 'e' + i, scene, green: false, when: 'Photo date', caption: '' })),
  },
];
item.before = { scene: 1, green: false, when: 'Photo date' };
item.after = { scene: 1, green: true, when: 'Photo date' };

const needs = [
  { project_eid: '2', project_name: 'Project name 2', status: 'late', what: 'Weed and erosion check', when: 'Check date' },
  { project_eid: '1', project_name: 'Project name 1', status: 'soon', what: 'Approval needed by', when: 'Due date' },
  { project_eid: '1', project_name: 'Project name 1', status: 'soon', what: 'Cleanup bond posted by', when: 'Due date' },
  { project_eid: '3', project_name: 'Project name 3', status: 'info', what: 'Monitoring visit', when: 'Visit date' },
  { project_eid: '4', project_name: 'Project name 4', status: 'info', what: 'Next study due', when: 'Due date' },
];

function screen(list) {
  return {
    version: 'phase-1',
    sync: { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' },
    storage: 'Under 1 KB on this device',
    projects: list,
    needs: list.length ? needs : [],
    coming: list.length
      ? { overdue: [needs[0]], week: [needs[1], needs[2]], later: [needs[3], needs[4]] }
      : { overdue: [], week: [], later: [] },
    photo_cards: list.map((p) => ({
      project_eid: p.eid,
      name: p.name,
      sha: null,
      when: 'Photo date',
      scene: p.scene,
      green: p.green,
    })),
  };
}

const cases = [
  ['laptop-home', '#home', 'default', false],
  ['laptop-item', '#project/2', 'default', false],
  ['laptop-quickcreate', '#new', 'default', false],
  ['laptop-comingup', '#coming', 'default', false],
  ['laptop-photos', '#photos', 'default', false],
  ['laptop-settings', '#settings', 'default', false],
  ['laptop-home-empty', '#home', 'empty', false],
  ['laptop-home-loading', '#home', 'loading', false],
  ['laptop-home-error', '#home', 'error', false],
  ['laptop-home-success', '#home', 'success', false],
  ['laptop-item-loading', '#project/2', 'loading', false],
  ['laptop-item-error', '#project/2', 'error', false],
  ['laptop-item-success', '#project/2', 'success', false],
];

function mime(file) {
  if (file.endsWith('.html')) return 'text/html';
  if (file.endsWith('.css')) return 'text/css';
  if (file.endsWith('.js')) return 'text/javascript';
  if (file.endsWith('.woff2')) return 'font/woff2';
  if (file.endsWith('.txt')) return 'text/plain';
  return 'application/octet-stream';
}

const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
  const rel = url === '/' ? '/index.html' : url;
  const file = path.join(ui, path.normalize(rel));
  if (!file.startsWith(ui) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404);
    res.end('missing');
    return;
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

const sizes = [[1440, 900], [1280, 800]];
const results = []; const fontReqs = [];
const AUDIT = fs.readFileSync('/tmp/face-audit/audit.js','utf8');
for (const [w, h] of sizes) {
  for (const [name, hash, state] of cases) {
    const page = await browser.newPage();
    page.on('request', r => { if (r.url().endsWith('.woff2')) fontReqs.push(r.url().split('/').pop()); });
    if (process.env.BLOCKFONT) { await page.setRequestInterception(true); page.on('request', r => r.url().endsWith('.woff2') ? r.abort() : r.continue()); }
    await page.setViewport({ width: w, height: h, deviceScaleFactor: 1 });
    const populated = state !== 'empty';
    const fixture = {
      state: state === 'success' ? 'default' : state,
      toast: state === 'success' ? (name.includes('item') ? 'Marked done' : 'Project created') : null,
      screen: screen(populated ? projects : []),
    };
    await page.evaluateOnNewDocument((fx) => { window.__reclamationFixture = fx; }, fixture);
    await page.goto(`http://127.0.0.1:${port}/index.html${hash}`, { waitUntil: 'networkidle0' });
    await page.evaluate(() => document.fonts.ready);
    if (state === 'loading') await page.waitForSelector('.spin');
    else if (state === 'error') await page.waitForSelector('.notice');
    else if (state === 'empty') await page.waitForSelector('.newtile.big');
    else if (name.includes('quickcreate')) await page.waitForSelector('.sheet');
    else await page.waitForSelector('h1');
    const res = await page.evaluate(AUDIT);
    res.name = name; res.w = w; res.fontReqs = fontReqs.splice(0);
    results.push(res);
    if (process.env.BLOCKFONT) { await page.screenshot({ path: path.join(outDir, name + '-nofont-' + w + '.png') }); }
    await page.close();
  }
}
await browser.close();
server.close();
fs.writeFileSync(outDir + '/audit' + (process.env.BLOCKFONT?'-nofont':'') + '.json', JSON.stringify(results, null, 1)); console.log('done');
