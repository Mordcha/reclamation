/* Spike screen. Talks to the Rust core through one JSON message.
   Android: window.Reclamation.postMessage returns a string.
   Windows: window.chrome.webview.postMessage, answer comes back async.
   Tiles and thumbs are local. This file has no remote URL. */

const PIN = { lat: 39.32, lon: -110.02 };
const MAP_ZOOM = 12;
const ROW = 96;
let seq = 1;
let thumbShas = [];
const thumbNodes = new Map();

function $(id) { return document.getElementById(id); }

async function coreCall(method, params) {
  const id = seq++;
  const req = JSON.stringify({ id, method, params: params || {} });
  if (window.Reclamation && typeof window.Reclamation.postMessage === "function") {
    return JSON.parse(window.Reclamation.postMessage(req));
  }
  if (window.chrome && window.chrome.webview) {
    return await new Promise((resolve) => {
      const onMsg = (event) => {
        let data = event.data;
        if (typeof data === "string") {
          try { data = JSON.parse(data); } catch (err) { return; }
        }
        if (data && data.id === id) {
          window.chrome.webview.removeEventListener("message", onMsg);
          resolve(data);
        }
      };
      window.chrome.webview.addEventListener("message", onMsg);
      window.chrome.webview.postMessage(req);
    });
  }
  return { ok: false, error: "Open this screen in the Reclamation shell." };
}

function thumbUrl(sha) {
  const base = window.SPIKE_THUMB_BASE || "";
  return base ? base + sha + ".thumb.jpg" : "";
}

function say(text) {
  $("readout").textContent = text;
}

async function saveReport(obj) {
  say(JSON.stringify(obj, null, 2));
  const res = await coreCall("write_report", obj);
  if (window.Reclamation && window.Reclamation.log) {
    window.Reclamation.log("SPIKE_REPORT " + JSON.stringify(obj));
  }
  return res;
}

function renderTimeline() {
  const scroller = $("timeline");
  const spacer = $("timeline-spacer");
  spacer.style.height = (thumbShas.length * ROW) + "px";
  const height = scroller.clientHeight || 480;
  const first = Math.max(0, Math.floor(scroller.scrollTop / ROW) - 4);
  const last = Math.min(thumbShas.length, Math.ceil((scroller.scrollTop + height) / ROW) + 4);
  for (const [index, node] of thumbNodes) {
    if (index < first || index >= last) {
      node.remove();
      thumbNodes.delete(index);
    }
  }
  for (let i = first; i < last; i++) {
    if (thumbNodes.has(i)) continue;
    const row = document.createElement("div");
    row.className = "thumb-row";
    row.style.top = (i * ROW) + "px";
    const img = document.createElement("img");
    img.width = 72;
    img.height = 72;
    img.alt = "Frame " + i;
    img.decoding = "async";
    const url = thumbUrl(thumbShas[i]);
    if (url) img.src = url;
    const cap = document.createElement("div");
    cap.textContent = "Frame " + i;
    row.append(img, cap);
    spacer.append(row);
    thumbNodes.set(i, row);
  }
}

async function loadThumbs() {
  say("Seeding 500 thumbnails…");
  const res = await coreCall("seed_timeline", { count: 500 });
  if (!res.ok) {
    say(res.error || "seed failed");
    return res;
  }
  thumbShas = res.result.shas;
  $("timeline-count").textContent = thumbShas.length + " thumbnails · seeded in " + res.result.ms + " ms";
  $("timeline").scrollTop = 0;
  renderTimeline();
  return res;
}

function channel(c) {
  c = c / 255;
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}
function luminance(rgb) {
  return 0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2]);
}
function contrast(a, b) {
  const l1 = luminance(a);
  const l2 = luminance(b);
  const hi = Math.max(l1, l2);
  const lo = Math.min(l1, l2);
  return (hi + 0.05) / (lo + 0.05);
}
function parseRgb(text) {
  const m = /rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/.exec(text || "");
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
}
function backgroundOf(el) {
  let node = el;
  while (node && node !== document.documentElement) {
    const bg = getComputedStyle(node).backgroundColor;
    const rgb = parseRgb(bg);
    if (rgb && !bg.startsWith("rgba(0, 0, 0, 0)") && bg !== "transparent") return rgb;
    node = node.parentElement;
  }
  return [255, 255, 255];
}

function measureSun() {
  let minContrast = 99;
  const samples = [];
  document.querySelectorAll("[data-contrast]").forEach((el) => {
    const fg = parseRgb(getComputedStyle(el).color);
    const bg = backgroundOf(el);
    if (!fg) return;
    const ratio = contrast(fg, bg);
    minContrast = Math.min(minContrast, ratio);
    samples.push({ text: el.textContent.trim().slice(0, 40), ratio: Math.round(ratio * 100) / 100 });
  });
  let minTap = 999;
  const taps = [];
  document.querySelectorAll("button").forEach((el) => {
    const rect = el.getBoundingClientRect();
    const size = Math.min(rect.width, rect.height);
    minTap = Math.min(minTap, size);
    taps.push({ label: (el.getAttribute("aria-label") || el.textContent || "").trim().slice(0, 32), w: Math.round(rect.width), h: Math.round(rect.height) });
  });
  return {
    min_contrast: Math.round(minContrast * 100) / 100,
    min_tap_px: Math.round(minTap * 10) / 10,
    samples,
    taps,
    pass: minContrast >= 7 && minTap >= 48,
  };
}

async function measureScroll() {
  if (thumbShas.length < 500) await loadThumbs();
  const scroller = $("timeline");
  renderTimeline();
  const samples = [];
  let last = performance.now();
  let running = true;
  function frame(now) {
    samples.push(now - last);
    last = now;
    if (running) requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
  const max = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
  const t0 = performance.now();
  const dur = 1600;
  await new Promise((resolve) => {
    function step(now) {
      const p = Math.min(1, (now - t0) / dur);
      scroller.scrollTop = max * (p * p * (3 - 2 * p));
      renderTimeline();
      if (p < 1) requestAnimationFrame(step);
      else resolve();
    }
    requestAnimationFrame(step);
  });
  running = false;
  const body = samples.slice(1).filter((n) => n >= 0).sort((a, b) => a - b);
  const pct = (p) => body.length ? body[Math.min(body.length - 1, Math.floor(p * (body.length - 1)))] : 0;
  const over32 = body.filter((n) => n > 32).length;
  return {
    frames: body.length,
    p50_ms: Math.round(pct(0.5) * 100) / 100,
    p95_ms: Math.round(pct(0.95) * 100) / 100,
    max_ms: Math.round((body[body.length - 1] || 0) * 100) / 100,
    over_32ms: over32,
  };
}

function worldPx(lat, lon, zoom) {
  const n = 1 << zoom;
  const x = (lon + 180) / 360 * n * 256;
  const latRad = lat * Math.PI / 180;
  const y = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * n * 256;
  return { x, y };
}

function loadImage(url) {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = url;
  });
}

async function drawMap() {
  const canvas = $("map");
  const ctx = canvas.getContext("2d");
  const cssW = canvas.clientWidth || 360;
  const cssH = canvas.clientHeight || 280;
  const dpr = Math.min(2, window.devicePixelRatio || 1);
  canvas.width = Math.round(cssW * dpr);
  canvas.height = Math.round(cssH * dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = "#f7f7f5";
  ctx.fillRect(0, 0, cssW, cssH);
  const center = worldPx(PIN.lat, PIN.lon, MAP_ZOOM);
  const originX = center.x - cssW / 2;
  const originY = center.y - cssH / 2;
  const x0 = Math.floor(originX / 256);
  const y0 = Math.floor(originY / 256);
  const x1 = Math.floor((originX + cssW) / 256);
  const y1 = Math.floor((originY + cssH) / 256);
  let loaded = 0;
  let missing = 0;
  for (let x = x0; x <= x1; x++) {
    for (let y = y0; y <= y1; y++) {
      const tile = await coreCall("tile", { z: MAP_ZOOM, x, y });
      const dx = x * 256 - originX;
      const dy = y * 256 - originY;
      if (!tile.ok || !tile.result || !tile.result.b64) {
        missing += 1;
        ctx.strokeStyle = "#4b4a47";
        ctx.strokeRect(dx + 8, dy + 8, 240, 240);
        continue;
      }
      const img = await loadImage("data:" + tile.result.mime + ";base64," + tile.result.b64);
      if (!img) { missing += 1; continue; }
      ctx.drawImage(img, dx, dy, 256, 256);
      loaded += 1;
    }
  }
  const pin = worldPx(PIN.lat, PIN.lon, MAP_ZOOM);
  const px = pin.x - originX;
  const py = pin.y - originY;
  ctx.fillStyle = "#7a2e22";
  ctx.beginPath();
  ctx.arc(px, py - 14, 10, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillRect(px - 2, py - 8, 4, 16);
  ctx.font = "600 17px Segoe UI, Roboto, sans-serif";
  ctx.fillText("Pin", px + 14, py - 8);
  return { loaded, missing, zoom: MAP_ZOOM, lat: PIN.lat, lon: PIN.lon, leaflet: false };
}

async function runAuto(phase) {
  try {
    if (phase === "core") {
      const created = await coreCall("create", {
        entity: "project",
        fields: { name: "North wash", phase: "Planning", site: "Site 1" },
      });
      const eid = created.result && created.result.eid;
      await coreCall("set_field", {
        entity: "project", eid, field: "note", value: "Kept across restart",
      });
      const ping = await coreCall("ping");
      const snap = await coreCall("snapshot");
      await saveReport({ phase, ok: !!(created.ok && ping.ok), eid, ping: ping.result, events: snap.result && snap.result.events });
      return;
    }
    if (phase === "core-verify") {
      const snap = await coreCall("snapshot");
      const text = JSON.stringify(snap);
      const ok = text.indexOf("Kept across restart") !== -1 && text.indexOf("North wash") !== -1;
      await saveReport({ phase, ok, events: snap.result && snap.result.events });
      return;
    }
    if (phase === "scroll") {
      const frames = await measureScroll();
      await saveReport({ phase, ok: frames.p95_ms <= 32, frames, thumbs: thumbShas.length });
      return;
    }
    if (phase === "map") {
      const map = await drawMap();
      await saveReport({ phase, ok: map.loaded > 0 && map.missing === 0, map });
      return;
    }
    if (phase === "contrast") {
      const sun = measureSun();
      await saveReport({ phase, ok: sun.pass, sun });
      return;
    }
    if (phase === "camera") {
      if (window.Reclamation && window.Reclamation.takePhoto) window.Reclamation.takePhoto();
      return;
    }
    if (phase === "camera-verify") {
      const snap = await coreCall("snapshot");
      const photos = (snap.result && snap.result.photos) || [];
      await saveReport({ phase, ok: photos.length > 0, photos: photos.length });
    }
  } catch (err) {
    await saveReport({ phase, ok: false, error: String(err) });
  }
}

window.runAuto = runAuto;
window.measureSun = measureSun;

$("timeline").addEventListener("scroll", renderTimeline, { passive: true });
$("load-thumbs").addEventListener("click", () => loadThumbs());
$("measure").addEventListener("click", async () => {
  const frames = await measureScroll();
  await saveReport({ phase: "scroll-manual", frames, thumbs: thumbShas.length });
});
$("show-map").addEventListener("click", async () => {
  const map = await drawMap();
  await saveReport({ phase: "map-manual", map });
});
$("check-sun").addEventListener("click", async () => {
  const sun = measureSun();
  await saveReport({ phase: "contrast-manual", sun });
});
$("share-log").addEventListener("click", () => {
  if (window.Reclamation && window.Reclamation.shareLog) window.Reclamation.shareLog();
  else say("Share log sends a note from the phone.");
});
$("take-photo").addEventListener("click", () => {
  if (window.Reclamation && window.Reclamation.takePhoto) window.Reclamation.takePhoto();
  else say("Taking a photo works on the phone, not on this Windows test.");
});
$("add").addEventListener("click", async () => {
  const res = await coreCall("create", {
    entity: "project",
    fields: { name: "Project name", phase: "Planning", site: "Site 1" },
  });
  if (res.ok) {
    $("empty").hidden = true;
    say("Created " + res.result.eid);
  } else say(res.error || "Create failed");
});
$("add-first").addEventListener("click", () => $("add").click());
$("menu").addEventListener("click", () => say("No menu in this test yet. Use Home, Photos, and Map."));
$("see-all").addEventListener("click", () => say("No full list in this test. These cards are samples."));
$("go-home").addEventListener("click", () => document.getElementById("sun").scrollIntoView({ block: "start" }));
$("go-photos").addEventListener("click", () => document.getElementById("photos").scrollIntoView({ block: "start" }));
$("go-map").addEventListener("click", async () => {
  document.getElementById("map-view").scrollIntoView({ block: "start" });
  await drawMap();
});
$("go-measure").addEventListener("click", async () => {
  document.getElementById("photos").scrollIntoView({ block: "start" });
  const frames = await measureScroll();
  await saveReport({ phase: "scroll-manual", frames, thumbs: thumbShas.length });
});
$("open-sample").addEventListener("click", async () => {
  say("This sample stays on one page. Photos are next, then the map.");
  document.getElementById("photos").scrollIntoView({ block: "start" });
  await drawMap();
});

if (!window.Reclamation && !(window.chrome && window.chrome.webview)) {
  say("Open this screen in the Reclamation shell to reach the core. Contrast and tap targets can still be measured here.");
}

function showSavedPhoto(sha) {
  if (!sha) return;
  thumbShas.push(sha);
  for (const node of thumbNodes.values()) node.remove();
  thumbNodes.clear();
  $("timeline-count").textContent = "1 new photo";
  const photos = document.getElementById("photos");
  if (photos) photos.scrollIntoView({ block: "start" });
  renderTimeline();
  say("Photo saved.");
}
window.showStatus = say;
window.showSavedPhoto = showSavedPhoto;

async function refreshEmpty() {
  const snap = await coreCall("snapshot");
  const projects = snap.ok && snap.result && snap.result.projects;
  if (projects && projects.length) $("empty").hidden = true;
}

window.onCoreReady = function () {
  refreshEmpty();
  drawMap();
};
