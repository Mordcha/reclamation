// Evidence for the four desktop fixes. Fixtures live only in this tool.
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
const outDir = path.join(root, 'evidence/fixes-1121');
const photoDir = '/tmp/sharp-photos';
const sha = 'a8467f781cf79569fcd0963872a28aa76e7094b872502919090104d2bacd9daf';
fs.mkdirSync(outDir, { recursive: true });

const owner = '43°03\'05.5"N 106°35\'34.2"W';
const address = '4600 Silver Hill Rd, Washington, DC 20233';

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
  }, over);
}

function screen(list, geo) {
  return {
    state: 'default',
    geo: geo || '',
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

function mime(file) {
  if (file.endsWith('.html')) return 'text/html';
  if (file.endsWith('.css')) return 'text/css';
  if (file.endsWith('.js')) return 'text/javascript';
  if (file.endsWith('.woff2')) return 'font/woff2';
  if (file.endsWith('.jpg') || file.endsWith('.jpeg')) return 'image/jpeg';
  return 'application/octet-stream';
}

const server = http.createServer((req, res) => {
  const url = decodeURIComponent(req.url.split('?')[0]);
  if (url.startsWith('/photos/')) {
    const file = path.join(photoDir, path.basename(url));
    if (!file.startsWith(photoDir) || !fs.existsSync(file)) {
      res.writeHead(404); res.end('missing'); return;
    }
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
  headless: 'new',
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--font-render-hinting=none'],
});

async function open(width, height, hash, fixture) {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument((fx) => {
    window.__reclamationFixture = fx;
    if (!fx.geo) return;
    window.fetch = async (url) => {
      if (String(url).indexOf('geo.census.gov') < 0) return { ok: false, json: async () => ({}) };
      if (fx.geo === 'hit') {
        return {
          ok: true,
          json: async () => ({ result: { addressMatches: [{ coordinates: { x: -76.92744, y: 38.8487 } }] } }),
        };
      }
      throw new Error('offline');
    };
  }, fixture);
  await page.goto(`http://127.0.0.1:${port}/index.html${hash}`, { waitUntil: 'networkidle0' });
  await page.evaluate(() => document.fonts.ready);
  return page;
}

async function shot(page, name) {
  const file = path.join(outDir, name);
  await page.screenshot({ path: file, fullPage: false });
  console.log('shot', name);
}

async function openLocation(page) {
  await page.waitForSelector('[data-prompt="location"]');
  await page.click('[data-prompt="location"]');
  await page.waitForSelector('[data-field="where"]');
  await page.click('[data-field="where"]');
}

for (const [w, h, suffix] of [[1440, 900, ''], [1280, 800, '-w1280']]) {
  const place = await open(w, h, '#project/cedar', screen([proj({})]));
  await openLocation(place);
  await place.keyboard.type(owner);
  const hint = await place.evaluate(() => {
    const sheet = document.querySelector('.sheet');
    return {
      text: sheet ? sheet.innerText : '',
      value: document.querySelector('[data-field="where"]').value,
    };
  });
  if (!hint.value.includes('43°03') || hint.text.includes('Type a latitude')) {
    throw new Error('location sheet rejected the coordinates: ' + JSON.stringify(hint));
  }
  if (!hint.text.includes('Paste from Google Maps')) {
    throw new Error('hint missing');
  }
  await shot(place, `location-sheet${suffix}.png`);
  await place.click('.sheet [data-act="save"]');
  await place.waitForFunction(() => document.body.innerText.includes('Found it on the map.'));
  const saved = await place.evaluate(() => {
    const p = window.__reclamationFixture.screen.projects[0];
    return { lat: p.lat, lon: p.lon, text: p.location_text };
  });
  if (Math.abs(saved.lat - 43.05153) > 0.00002 || Math.abs(saved.lon + 106.59283) > 0.00002) {
    throw new Error('parsed coordinates were ' + JSON.stringify(saved));
  }
  if (saved.text !== owner) throw new Error('original text was not kept');
  await place.close();

  const found = await open(w, h, '#project/cedar', screen([proj({})], 'hit'));
  await openLocation(found);
  await found.keyboard.type(address);
  await found.click('.sheet [data-act="save"]');
  await found.waitForFunction(() => document.body.innerText.includes('Found it on the map.'));
  const foundState = await found.evaluate(() => {
    const p = window.__reclamationFixture.screen.projects[0];
    return { lat: p.lat, lon: p.lon, text: p.location_text, body: document.body.innerText };
  });
  if (foundState.text !== address || typeof foundState.lat !== 'number') {
    throw new Error('address was not placed: ' + JSON.stringify(foundState));
  }
  if (!foundState.body.includes(address)) throw new Error('address not shown');
  await found.evaluate(() => document.querySelector('.map-cap').scrollIntoView({ block: 'end' }));
  await shot(found, `address-found${suffix}.png`);
  await found.close();

  const missed = await open(w, h, '#project/cedar', screen([proj({})], 'miss'));
  await openLocation(missed);
  await missed.keyboard.type(address);
  await missed.click('.sheet [data-act="save"]');
  await missed.waitForFunction(() => document.body.innerText.includes("Couldn't place it on the map yet."));
  const missedState = await missed.evaluate(() => {
    const p = window.__reclamationFixture.screen.projects[0];
    return { lat: p.lat, text: p.location_text };
  });
  if (missedState.text !== address || missedState.lat !== null) {
    throw new Error('address was not kept: ' + JSON.stringify(missedState));
  }
  await missed.evaluate(() => document.querySelector('.map-cap').scrollIntoView({ block: 'end' }));
  const mapState = await missed.evaluate(() => {
    const map = document.querySelector('.map');
    const cap = document.querySelector('.map-cap').innerText;
    return { pin: map.innerHTML.includes('C-14 -20'), cap };
  });
  if (mapState.pin || !mapState.cap.includes('tap to set it by hand')) {
    throw new Error('map still shows a pin: ' + JSON.stringify(mapState));
  }
  await shot(missed, `address-missing${suffix}.png`);
  if (!suffix) {
    await missed.evaluate(() => document.querySelector('.fill').scrollIntoView({ block: 'center' }));
    const fill = await missed.evaluate(() => document.querySelector('.fill').innerText);
    if (fill.includes('Add the location') || !fill.includes('Add the land manager')) {
      throw new Error('fill list: ' + fill);
    }
    await shot(missed, 'fill-after-location.png');
  }
  await missed.close();

  const focus = await open(w, h, '#project/cedar', screen([proj({})]));
  await openLocation(focus);
  await focus.keyboard.type('North ');
  const before = await focus.evaluate(() => {
    const el = document.querySelector('[data-field="where"]');
    return { value: el.value, active: document.activeElement === el, start: el.selectionStart };
  });
  if (before.value !== 'North ' || !before.active || before.start !== 6) {
    throw new Error('focus before failed ' + JSON.stringify(before));
  }
  await shot(focus, `focus-before${suffix}.png`);
  await focus.evaluate(() => document.querySelector('[data-act="fold"]').click());
  await focus.keyboard.type('fork');
  const after = await focus.evaluate(() => {
    const el = document.querySelector('[data-field="where"]');
    return {
      value: el && el.value,
      active: document.activeElement === el,
      start: el && el.selectionStart,
    };
  });
  if (!after.active || after.value !== 'North fork' || after.start !== 10) {
    throw new Error('typing did not continue after the refresh: ' + JSON.stringify(after));
  }
  await shot(focus, `focus-after${suffix}.png`);
  await focus.close();

  const hero = await open(w, h, '#project/cedar', screen([proj({ hero_sha: sha })]));
  await hero.waitForSelector('.hero-photo image');
  const loaded = await hero.evaluate(() => {
    const image = document.querySelector('.hero-photo image');
    const href = image.getAttribute('href') || '';
    return { href, complete: image.getBoundingClientRect().width > 100 };
  });
  if (!loaded.href.endsWith('.screen.jpg') || !loaded.complete) {
    throw new Error('hero is not using the screen copy: ' + JSON.stringify(loaded));
  }
  await shot(hero, `hero-view${suffix}.png`);
  await hero.close();
}

await browser.close();
server.close();

const { createRequire: req2 } = await import('node:module');
void req2;
execFileSync('python3', ['-'], {
  input: `
from PIL import Image, ImageDraw, ImageFont
import os
out = ${JSON.stringify(outDir)}
sha = ${JSON.stringify(sha)}
screen = Image.open(os.path.join(${JSON.stringify(photoDir)}, sha + '.screen.jpg')).convert('RGB')
crop = screen.crop((780, 180, 1180, 580))
for suffix in ['', '-w1280']:
    view = Image.open(os.path.join(out, f'hero-view{suffix}.png')).convert('RGB')
    side = max(view.height, crop.height + 48)
    canvas = Image.new('RGB', (view.width + crop.width + 36, side), (247, 247, 245))
    canvas.paste(view, (0, 0))
    canvas.paste(crop, (view.width + 24, 24))
    draw = ImageDraw.Draw(canvas)
    draw.text((view.width + 24, crop.height + 32), '100% crop of the screen copy', fill=(20, 20, 18))
    canvas.save(os.path.join(out, f'hero-sharp{suffix}.png'))
    os.remove(os.path.join(out, f'hero-view{suffix}.png'))
print('composited')
`,
});
