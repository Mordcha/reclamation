// Phase-change screens for Face. Fixtures live only in this tool.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const require = createRequire('/tmp/p1shot/package.json');
const puppeteer = require('puppeteer-core');

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ui = path.join(root, 'ui');
const outDir = path.join(root, 'evidence/phase');
fs.mkdirSync(outDir, { recursive: true });

function proj(over) {
  return Object.assign({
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
  }, over);
}

function screen(list, toast) {
  return {
    state: 'default',
    toast: toast || null,
    screen: {
      version: '0.1.0',
      sync: { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' },
      storage: 'Under 1 KB on this device',
      projects: list,
      needs: [],
      coming: { overdue: [], week: [], later: [] },
      photo_cards: [],
    },
  };
}

const before = proj({});
const building = proj({
  phase: 2,
  phase_name: 'Building',
  next: 'Last inspection',
  green: false,
});
const backFrom = proj({
  phase: 2,
  phase_name: 'Building',
  next: 'Last inspection',
});
const last = proj({
  eid: 'bond',
  name: 'Open wash',
  phase: 8,
  phase_name: 'Bond release',
  next: 'Agency visit',
});
const noNext = proj({
  eid: 'quiet',
  name: 'Open wash',
  phase: 1,
  phase_name: 'Getting approvals',
  next: 'Approval needed by',
});

function mime(file) {
  if (file.endsWith('.html')) return 'text/html';
  if (file.endsWith('.css')) return 'text/css';
  if (file.endsWith('.js')) return 'text/javascript';
  if (file.endsWith('.woff2')) return 'font/woff2';
  return 'application/octet-stream';
}

const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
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
  headless: 'new',
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--font-render-hinting=none'],
});

async function open(width, height, hash, fixture) {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument((fx) => { window.__reclamationFixture = fx; }, fixture);
  await page.goto(`http://127.0.0.1:${port}/index.html${hash}`, { waitUntil: 'networkidle0' });
  await page.evaluate(() => document.fonts.ready);
  return page;
}

async function save(page, name) {
  const file = path.join(outDir, name);
  await page.screenshot({ path: file, fullPage: false });
  console.log('shot', name);
  await page.close();
}

const only = process.env.PHASE_ONLY || '';
function wanted(base) {
  return !only || only === base;
}

for (const [w, h, suffix] of [[1440, 900, ''], [1280, 800, '-w1280']]) {
  if (wanted('phase-before')) {
  const start = await open(w, h, '#project/cedar', screen([before]));
  await start.waitForSelector('[data-act="phase"]');
  const small = await start.evaluate(() => [...document.querySelectorAll('[data-act="phase"]')].filter((el) => {
    const r = el.getBoundingClientRect();
    return r.width < 48 || r.height < 48;
  }).map((el) => el.getAttribute('aria-label')));
  if (small.length) console.log('UNDER 48', w, small);
  await save(start, `phase-before${suffix}.png`);
  }

  if (wanted('phase-confirm-forward')) {
  const forward = await open(w, h, '#project/cedar', screen([before]));
  await forward.waitForSelector('[data-phase="2"]');
  await forward.click('[data-phase="2"]');
  await forward.waitForFunction(() => document.body.innerText.includes('Move Cedar draw to Building?'));
  await save(forward, `phase-confirm-forward${suffix}.png`);
  }

  if (wanted('phase-confirm-back')) {
  const backward = await open(w, h, '#project/cedar', screen([backFrom]));
  await backward.waitForSelector('[data-phase="1"]');
  await backward.click('[data-phase="1"]');
  await backward.waitForFunction(() => document.body.innerText.includes('earlier phase'));
  await save(backward, `phase-confirm-back${suffix}.png`);
  }

  if (wanted('phase-after')) {
  const after = await open(w, h, '#project/cedar', screen([building], 'Moved to Building'));
  await after.waitForFunction(() => document.body.innerText.includes('Moved to Building') && document.body.innerText.includes('Phase 3 of 9'));
  await save(after, `phase-after${suffix}.png`);
  }

  if (wanted('phase-home-after')) {
  const home = await open(w, h, '#home', screen([building]));
  await home.waitForFunction(() => document.body.innerText.includes('Last inspection') && document.body.innerText.includes('Phase 3 of 9'));
  await save(home, `phase-home-after${suffix}.png`);
  }

  if (wanted('phase-last')) {
  const end = await open(w, h, '#project/bond', screen([last]));
  await end.waitForFunction(() => document.body.innerText.includes('Bond release') && document.body.innerText.includes('Phase 9 of 9'));
  await save(end, `phase-last${suffix}.png`);
  }

  if (wanted('phase-no-next')) {
  const quiet = await open(w, h, '#project/quiet', screen([noNext]));
  await quiet.waitForFunction(() => document.body.innerText.includes('No date yet') && !document.body.innerText.includes('Mark done'));
  await save(quiet, `phase-no-next${suffix}.png`);
  }

  if (wanted('phase-form-warning')) {
  const warn = await open(w, h, '#new', screen([before]));
  await warn.waitForSelector('.sheet');
  await warn.click('[data-act="create"]');
  await warn.waitForSelector('.sheet .notice');
  await save(warn, `phase-form-warning${suffix}.png`);
  }
}

await browser.close();
server.close();
