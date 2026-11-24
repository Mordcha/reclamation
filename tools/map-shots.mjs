// Project-page map shots.
// Tiles are the committed USGS sample, read from disk. The browser is
// blocked from reaching USGS, so a painted map is the offline cache path.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';

const require = createRequire('/tmp/mapshot/package.json');
const puppeteer = require('puppeteer-core');

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ui = path.join(root, 'ui');
const outDir = process.env.MAP_SHOT_DIR || path.join(root, 'evidence/map');
fs.mkdirSync(outDir, { recursive: true });

const PHASES = ['Planning', 'Getting approvals', 'Building', 'Running', 'Early cleanup', 'Closing earthwork', 'Final reseeding', 'Watching regrowth', 'Bond release'];

function tilesFromSample() {
  const db = new DatabaseSync(path.join(root, 'fixtures/usgs-topo-sample.mbtiles'), { readOnly: true });
  const rows = db.prepare('SELECT zoom_level, tile_column, tile_row, tile_data FROM tiles WHERE zoom_level = 13').all();
  const tiles = {};
  for (const row of rows) {
    const z = row.zoom_level;
    const x = row.tile_column;
    const y = (1 << z) - 1 - row.tile_row;
    tiles[`${z}/${x}/${y}`] = {
      b64: Buffer.from(row.tile_data).toString('base64'),
      mime: 'image/jpeg',
    };
  }
  db.close();
  return tiles;
}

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
    location_text: '',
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

const placed = proj({
  eid: '2',
  name: 'Project name 2',
  site: 'Site 2',
  phase: 4,
  status: 'late',
  next: 'Weed and erosion check',
  when: 'Check date',
  left: 'Days overdue',
  scene: 1,
  lat: 39.32,
  lon: -110.02,
  approvals: [{ eid: 'a', title: 'Approval name', issuer: 'Who issues it', status: 'Due soon', kind: 'soon', needed_by: 'Date needed' }],
  bond: { holder: 'Who holds the bond', type: 'Bond type', amount: '', posted: 'Date posted' },
  bond_word: 'Waiting',
  bond_kind: 'info',
  people: [{ eid: 'pe', role: 'Role', name: 'Name' }],
  notes: [{ eid: 'n', title: 'Note title', when: 'Note date', body: '' }],
  groups: [{
    phase_name: 'Early cleanup',
    label: 'This phase',
    photos: [1, 2, 3].map((scene, i) => ({ eid: 't' + i, scene, green: true, when: 'Photo date', caption: '' })),
  }],
  before: { scene: 1, green: false, when: 'Photo date' },
  after: { scene: 1, green: true, when: 'Photo date' },
});

const unplaced = proj({
  eid: '1',
  name: 'Project name 1',
  site: 'Site 1',
  phase: 1,
  status: 'soon',
  next: 'Approval needed by',
  when: 'Due date',
  left: 'Time until due',
  scene: 0,
  fill: ['Add the location', 'Add the land manager', 'Add key dates'],
});

function mime(file) {
  if (file.endsWith('.html')) return 'text/html';
  if (file.endsWith('.css')) return 'text/css';
  if (file.endsWith('.js')) return 'text/javascript';
  if (file.endsWith('.woff2')) return 'font/woff2';
  return 'application/octet-stream';
}

const cachedTiles = tilesFromSample();
if (Object.keys(cachedTiles).length < 9) {
  throw new Error('expected the USGS sample to hold the zoom 13 neighborhood');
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

function install(mode, projects, tiles) {
  const screen = {
    version: '0.1.0',
    sync: { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' },
    storage: 'Under 1 KB on this device',
    projects,
    needs: [],
    coming: { overdue: [], week: [], later: [] },
    photo_cards: [],
  };
  window.__reclamationFixture = { state: 'default', screen };
  if (mode === 'cached' || mode === 'offline') {
    window.__reclamationTiles = mode === 'cached' ? tiles : {};
    window.__reclamationTilesOffline = true;
  }
}

async function shoot(name, width, height, hash, mode, projects) {
  const page = await browser.newPage();
  const blocked = [];
  await page.setRequestInterception(true);
  page.on('request', (req) => {
    const url = req.url();
    if (url.includes('nationalmap.gov') || url.includes('usgs.gov')) {
      blocked.push(url);
      req.abort();
      return;
    }
    req.continue();
  });
  await page.setViewport({ width, height, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument(install, mode, projects, cachedTiles);
  await page.goto(`http://127.0.0.1:${port}/index.html${hash}`, { waitUntil: 'networkidle0' });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() => {
    const map = document.querySelector('.map');
    return !!(map && (map.querySelector('canvas') || map.querySelector('.map-note') || map.querySelector('svg')));
  }, { timeout: 15000 });
  if (mode === 'cached') {
    await page.waitForSelector('.map canvas');
    await page.waitForSelector('.map-source');
  }
  if (mode === 'offline') await page.waitForSelector('.map-note');
  await page.evaluate(() => {
    const card = document.querySelector('.mapc');
    if (card) card.scrollIntoView({ block: 'center', inline: 'nearest' });
  });
  await new Promise((r) => setTimeout(r, 250));
  const file = path.join(outDir, name);
  await page.screenshot({ path: file });
  const report = await page.evaluate(() => {
    const map = document.querySelector('.map');
    const canvas = map && map.querySelector('canvas');
    let ink = 0;
    if (canvas) {
      const ctx = canvas.getContext('2d');
      const w = canvas.width;
      const h = canvas.height;
      for (const [px, py] of [[0.15, 0.35], [0.72, 0.4], [0.4, 0.75], [0.85, 0.2]]) {
        const pix = ctx.getImageData(Math.floor(w * px), Math.floor(h * py), 1, 1).data;
        const paper = pix[0] === 247 && pix[1] === 247 && pix[2] === 245;
        if (!paper) ink += 1;
      }
    }
    const text = document.body.innerText;
    return {
      title: (document.querySelector('h1') || {}).textContent || '',
      source: (document.querySelector('.map-source') || {}).textContent || '',
      note: (document.querySelector('.map-note') || {}).textContent || '',
      gap: (document.querySelector('.map-gap') || {}).textContent || '',
      tap: (() => {
        const hint = document.querySelector('[data-tap]');
        if (!hint || hint.hidden) return '';
        return hint.textContent || '';
      })(),
      alert: !!document.querySelector('[role="alert"]'),
      canvas: !!canvas,
      svg: !!(map && map.querySelector('svg')),
      ink,
      calculated: text.includes('Nothing is calculated'),
    };
  });
  console.log(name, JSON.stringify(report), 'blocked', blocked.length);
  await page.close();
  return { file, report, blocked };
}

const projects = [unplaced, placed];
const only = process.env.MAP_ONLY || '';
const want = (name) => !only || name.includes(only);
const results = [];
if (want('project-map.png')) results.push(await shoot('project-map.png', 1440, 900, '#project/2', 'cached', projects));
if (want('project-map-w1280.png')) results.push(await shoot('project-map-w1280.png', 1280, 800, '#project/2', 'cached', projects));
if (want('offline')) results.push(await shoot('project-map-offline.png', 1440, 900, '#project/2', 'offline', projects));
const empty = want('empty') ? await shoot('project-map-empty-check.png', 1440, 900, '#project/1', 'empty', projects) : null;

await browser.close();
server.close();

function fail(msg) {
  console.error(msg);
  process.exitCode = 1;
}

for (const shot of results) {
  if (shot.file.endsWith('project-map-offline.png')) continue;
  if (!shot.report.canvas || shot.report.ink < 2) fail(shot.file + ' did not paint map ink');
  if (shot.report.source !== 'Map: U.S. Geological Survey') fail(shot.file + ' missing USGS line');
  if (shot.report.note || shot.report.gap || shot.report.alert) fail(shot.file + ' showed a note or an alert');
  if (shot.report.tap !== 'Tap the map to move the pin') fail(shot.file + ' hid the tap line');
  if (shot.blocked.length) fail(shot.file + ' reached USGS');
}
const offline = results.find((shot) => shot.file.endsWith('project-map-offline.png'));
if (offline) {
  if (offline.report.canvas || offline.report.svg) fail('offline shot still drew a map picture');
  if (offline.report.note !== "You're offline, and the map for this place isn't saved on this computer yet.") fail('offline note mismatch: ' + offline.report.note);
  if (offline.report.tap) fail('offline shot still says to tap the map');
  if (offline.report.alert) fail('offline shot used an error notice');
}
if (empty && (!empty.report.svg || empty.report.canvas || empty.report.note)) fail('empty location state changed');
if (process.exitCode) process.exit(process.exitCode);
console.log('ok', outDir);
