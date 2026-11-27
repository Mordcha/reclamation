// Renders People, Equipment, and Calendar from the core's sample screen.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';

const require = createRequire('/tmp/ops-shot/package.json');
const puppeteer = require('puppeteer-core');

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ui = path.join(root, 'ui');
const outDir = process.env.OPS_SHOTS || '/opt/cursor/artifacts';
fs.mkdirSync(outDir, { recursive: true });

const exported = spawnSync('cargo', ['run', '-q', '-p', 'reclamation-core', '--example', 'export_ops'], {
  cwd: root,
  encoding: 'utf8',
  maxBuffer: 20 * 1024 * 1024,
});
if (exported.status !== 0) {
  console.error(exported.stderr || exported.stdout);
  process.exit(exported.status || 1);
}
const screen = JSON.parse(exported.stdout);

const chrome = [
  '/usr/bin/google-chrome',
  '/usr/bin/google-chrome-stable',
  '/usr/bin/chromium',
  '/usr/bin/chromium-browser',
].find((bin) => fs.existsSync(bin));
if (!chrome) {
  console.error('no chrome binary');
  process.exit(1);
}

const types = {
  '.html': 'text/html',
  '.css': 'text/css',
  '.js': 'text/javascript',
  '.woff2': 'font/woff2',
  '.svg': 'image/svg+xml',
};

const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://127.0.0.1');
  const rel = decodeURIComponent(url.pathname === '/' ? '/index.html' : url.pathname);
  if (rel === '/favicon.ico') {
    res.writeHead(204);
    res.end();
    return;
  }
  const file = path.join(ui, path.normalize(rel));
  if (!file.startsWith(ui) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404);
    res.end('missing');
    return;
  }
  res.writeHead(200, { 'content-type': types[path.extname(file)] || 'application/octet-stream' });
  fs.createReadStream(file).pipe(res);
});

await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const port = server.address().port;
const browser = await puppeteer.launch({
  executablePath: chrome,
  headless: 'new',
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--lang=en-US'],
});

const shots = [
  ['people', '#people', 'people'],
  ['equipment', '#equipment', 'equipment'],
  ['calendar-month', '#calendar', 'month'],
  ['calendar-list', '#calendar', 'list'],
  ['booking-overlap', '#calendar', 'overlap'],
  ['project-crew', '', 'project'],
];

const problems = [];

function projectWithCrew() {
  const projects = screen.projects || [];
  return projects.find((p) => ((p.schedule || {}).current || []).length || ((p.schedule || {}).upcoming || []).length || ((p.schedule || {}).past || []).length) || projects[0];
}

async function audit(page, name) {
  const result = await page.evaluate(() => {
    const doc = document.documentElement;
    const bodySize = parseFloat(getComputedStyle(document.body).fontSize);
    const small = [];
    document.querySelectorAll('body *').forEach((el) => {
      const size = parseFloat(getComputedStyle(el).fontSize);
      if (size && size < 15 && el.getClientRects().length) {
        small.push((el.className && String(el.className).slice(0, 40)) + ' ' + size);
      }
    });
    const taps = [];
    document.querySelectorAll('button, a, input, select, textarea, .ops-chip, .ops-row, .cal-event, .cal-list-row, .ops-book-row').forEach((el) => {
      const box = el.getBoundingClientRect();
      if (box.width === 0 || box.height === 0) return;
      if (box.width < 48 || box.height < 48) {
        const label = (el.getAttribute('aria-label') || el.textContent || el.className || '').trim().slice(0, 40);
        taps.push(label + ' ' + Math.round(box.width) + 'x' + Math.round(box.height));
      }
    });
    return {
      scrollX: doc.scrollWidth - doc.clientWidth,
      bodySize,
      small: small.slice(0, 8),
      taps: taps.slice(0, 12),
      crumbs: (document.querySelector('.crumbs') || {}).innerText || '',
    };
  });
  if (result.scrollX > 1) problems.push(name + ' horizontal scroll ' + result.scrollX);
  if (result.bodySize < 15) problems.push(name + ' body font ' + result.bodySize);
  if (result.small.length) problems.push(name + ' small text ' + result.small.join(' | '));
  if (result.taps.length) problems.push(name + ' tap ' + result.taps.join(' | '));
  return result;
}

for (const width of [1440, 1280]) {
  const page = await browser.newPage();
  const logs = [];
  page.on('pageerror', (err) => logs.push(String(err)));
  page.on('console', (msg) => {
    if (msg.type() === 'error') logs.push(msg.text());
  });
  await page.setViewport({ width, height: 900, deviceScaleFactor: 1 });
  await page.evaluateOnNewDocument((payload) => {
    window.__reclamationFixture = { state: 'ready', screen: payload };
  }, screen);

  for (const [name, hash, mode] of shots) {
    const target = mode === 'project' ? '#project/' + projectWithCrew().eid : hash;
    await page.goto('http://127.0.0.1:' + port + '/index.html?shot=' + name + '-' + width + target, { waitUntil: 'networkidle0' });
    if (mode === 'list') {
      await page.click('[data-mode="list"]');
      await page.waitForSelector('.cal-list-row, .cal-list');
    }
    if (mode === 'overlap') {
      const opened = await page.evaluate(() => {
        const row = document.querySelector('.cal-event.is-conflict, .ops-book-row.is-conflict, .cal-list-row.is-conflict');
        if (!row) return false;
        row.click();
        return true;
      });
      if (!opened) problems.push(width + ' overlap control missing');
      await page.waitForSelector('.ops-conflict-box:not([hidden])');
      const changed = await page.evaluate(() => {
        const start = document.querySelector('.sheet [data-field="start_date"]');
        const end = document.querySelector('.sheet [data-field="end_date"]');
        if (!start || !end) return 'no dates';
        const oldStart = start.value;
        const oldEnd = end.value;
        start.value = '2027-03-01';
        end.value = '2027-03-02';
        end.dispatchEvent(new Event('change', { bubbles: true }));
        const hidden = document.querySelector('[data-conflict-box]').hidden;
        start.value = oldStart;
        end.value = oldEnd;
        end.dispatchEvent(new Event('change', { bubbles: true }));
        const shown = !document.querySelector('[data-conflict-box]').hidden;
        return hidden && shown ? 'live' : 'stuck hidden=' + hidden + ' shown=' + shown;
      });
      if (changed !== 'live') problems.push(width + ' overlap live update ' + changed);
    }
    if (mode === 'project') {
      const open = await page.$('details summary');
      if (open) {
        const people = await page.evaluate(() => {
          const heads = Array.from(document.querySelectorAll('details summary'));
          const hit = heads.find((node) => node.textContent.includes('People and equipment'));
          if (hit && !hit.parentElement.open) hit.click();
          return !!document.querySelector('.sched');
        });
        if (!people) problems.push(width + ' project crew section missing');
      }
    }
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => resolve())));
    const auditResult = await audit(page, width + ' ' + name);
    const file = path.join(outDir, 'ops-' + name + '-w' + width + '.png');
    await page.screenshot({ path: file, fullPage: mode !== 'overlap' });
    console.log(file, auditResult.crumbs.replace(/\s+/g, ' ').slice(0, 80), 'scroll', auditResult.scrollX);
  }
  if (logs.length) problems.push(width + ' console ' + logs.slice(0, 4).join(' | '));
  await page.close();
}

await browser.close();
server.close();
if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('ops shots ok');
