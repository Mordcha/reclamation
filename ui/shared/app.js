/* Reclamation. Face v1 markup, wired to the change log. No sample projects. */
(function () {
  const PHASES = ['Planning', 'Getting approvals', 'Building', 'Running', 'Early cleanup', 'Closing earthwork', 'Final reseeding', 'Watching regrowth', 'Bond release'];
  const ST = { late: ['Overdue', 'alert'], soon: ['Due soon', 'clock'], ok: ['On track', 'check'], info: ['This week', 'cal'], done: ['Done', 'check'] };
  const I = {
    home: '<path d="M3 11 12 4l9 7"/><path d="M5 10v10h14V10"/>',
    cal: '<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>',
    photo: '<rect x="3" y="5" width="18" height="14" rx="2"/><circle cx="9" cy="10" r="2"/><path d="m21 17-5-5-9 7"/>',
    gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9 7 7M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1"/>',
    search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-4-4"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    alert: '<path d="M12 3 2 20h20L12 3z"/><path d="M12 10v4M12 17v.5"/>',
    check: '<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>',
    menu: '<path d="M4 7h16M4 12h16M4 17h16"/>',
    fold: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16M15 10l-2 2 2 2"/>',
    unfold: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16M13 10l2 2-2 2"/>',
    pin: '<path d="M12 21s-7-6-7-12a7 7 0 0 1 14 0c0 6-7 12-7 12z"/><circle cx="12" cy="9" r="2.5"/>',
    camera: '<path d="M4 8h3l2-3h6l2 3h3v11H4z"/><circle cx="12" cy="13" r="3.5"/>',
    note: '<path d="M5 4h10l4 4v12H5z"/><path d="M9 12h6M9 16h4"/>',
    sync: '<path d="M20 12a8 8 0 0 1-14 5M4 12a8 8 0 0 1 14-5"/><path d="M18 3v4h-4M6 21v-4h4"/>',
    x: '<path d="M6 6l12 12M18 6 6 18"/>',
    chev: '<path d="m9 6 6 6-6 6"/>',
    back: '<path d="m15 6-6 6 6 6"/>',
    route: '<path d="M5 19 19 5M19 5h-6M19 5v6"/>',
    done: '<path d="m5 12 4 4 10-10"/>',
    load: '<path d="M12 3a9 9 0 1 0 9 9"/>',
    folder: '<path d="M3 6h6l2 2h10v11H3z"/>',
    info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.5v.5"/>',
  };

  const ic = (n, cls) => `<svg class="i ${cls || ''}" viewBox="0 0 24 24" aria-hidden="true">${I[n] || ''}</svg>`;
  const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const status = (k, word) => {
    const pair = ST[k] || ST.info;
    return `<span class="status ${esc(k)}">${ic(pair[1])}<span>${esc(word || pair[0])}</span></span>`;
  };

  function scene(n, green) {
    const g = green ? 'var(--green)' : 'var(--ground)';
    const hills = [
      'M0 120 C80 70 160 90 240 60 C300 40 360 80 400 70 V225 H0Z',
      'M0 100 C60 80 140 60 220 85 C300 110 340 70 400 80 V225 H0Z',
      'M0 90 C100 60 180 110 260 70 C320 45 370 60 400 55 V225 H0Z',
      'M0 110 C90 95 150 50 230 70 C310 90 350 60 400 90 V225 H0Z',
    ][n % 4];
    const pad = green ? '' : (n % 2 ? '<rect x="150" y="150" width="120" height="34" rx="4" fill="var(--pad)"/>' : '<path d="M120 170 h170 l-20 22 h-130z" fill="var(--pad)"/>');
    const tufts = green ? '<g fill="var(--green2)"><circle cx="60" cy="175" r="9"/><circle cx="120" cy="190" r="7"/><circle cx="210" cy="172" r="10"/><circle cx="300" cy="188" r="8"/><circle cx="350" cy="170" r="7"/><circle cx="170" cy="200" r="6"/></g>' : '';
    return `<svg viewBox="0 0 400 225" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Site photo"><rect width="400" height="225" fill="var(--sky)"/><path d="${hills}" fill="var(--hill1)"/><path d="M0 150 C120 120 260 140 400 125 V225 H0Z" fill="var(--hill2)" opacity=".55"/><path d="M0 160 C140 150 260 165 400 150 V225 H0Z" fill="${g}"/>${pad}${tufts}</svg>`;
  }

  function photoSha(spec) {
    if (!spec) return '';
    return spec.sha || spec.hero_sha || '';
  }

  function photoFile(sha, cls) {
    const tiny = cls && cls.indexOf('thumb') >= 0;
    return tiny ? sha + '.thumb.jpg' : sha + '.screen.jpg';
  }

  function photoMarkup(spec, cls) {
    const extra = cls ? ` ${cls}` : '';
    const sha = photoSha(spec);
    if (sha) {
      const src = 'photos/' + photoFile(sha, cls);
      const full = cls && cls.indexOf('thumb') >= 0 ? '' : ` data-full="${esc('photos/' + sha + '.jpg')}"`;
      return `<span class="photo${extra}"><svg viewBox="0 0 400 225" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Site photo"><image href="${esc(src)}"${full} width="400" height="225" preserveAspectRatio="xMidYMid slice"/></svg></span>`;
    }
    const n = spec && spec.scene != null ? spec.scene : 0;
    const green = !!(spec && spec.green);
    return `<span class="photo${extra}">${scene(n, green)}</span>`;
  }

  function sceneOf(spec) {
    const sha = photoSha(spec);
    if (sha) {
      const src = 'photos/' + sha + '.screen.jpg';
      return `<svg viewBox="0 0 400 225" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Site photo"><image href="${esc(src)}" data-full="${esc('photos/' + sha + '.jpg')}" width="400" height="225" preserveAspectRatio="xMidYMid slice"/></svg>`;
    }
    const n = spec && spec.scene != null ? spec.scene : 0;
    return scene(n, !!(spec && spec.green));
  }

  const bar = (p) => `<div class="bar" role="img" aria-label="Phase ${p + 1} of 9"><i style="width:${Math.round((p + 1) / 9 * 100)}%"></i></div>`;
  const phaseLine = (p, name) => `<div class="pl"><b>${esc(name || PHASES[p] || 'Planning')}</b> <span class="sec">· Phase ${p + 1} of 9</span></div>`;

  let view = 'home';
  let pid = '';
  let sheet = null;
  let moveTo = 0;
  let toast = null;
  let toastUndo = null;
  let toastTimer = null;
  let menuOpen = false;
  let folded = false;
  let search = '';
  let searchFocused = false;
  let focusSheet = false;
  let loadState = 'loading';
  let model = { projects: [], needs: [], coming: { overdue: [], week: [], later: [] }, photo_cards: [], sync: { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' }, storage: 'Under 1 KB on this device', version: '' };
  let pendingPhoto = null;
  let sheetError = '';
  let notice = null;
  let pairEid = '';
  let pairSide = 'before';
  let pairMode = 'add';
  let pairPickBefore = null;
  let pairPickAfter = null;
  let pairLabelDraft = '';
  let previewEid = '';
  let rebuildSheet = false;
  const waiters = new Map();
  let seq = 1;

  try {
    folded = localStorage.getItem('reclamation.fold') === '1';
  } catch (e) { /* the fold is only a local preference */ }

  function tzOff() { return -new Date().getTimezoneOffset(); }

  function rpc(method, params) {
    const fixture = window.__reclamationFixture;
    if (fixture) return fixtureRpc(method, params, fixture);
    const id = seq++;
    return new Promise((resolve) => {
      waiters.set(id, resolve);
      const body = JSON.stringify({ id, method, params: params || {} });
      if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(body);
      } else {
        waiters.delete(id);
        resolve({ id, ok: false, error: 'Could not open your projects' });
      }
    });
  }

  function fixtureRpc(method, params, fixture) {
    if (fixture.state === 'error' && (method === 'screen' || method === 'ping')) {
      return Promise.resolve({ ok: false, error: 'Could not open your projects' });
    }
    if (method === 'screen') return Promise.resolve({ ok: true, result: fixture.screen });
    if (method === 'tile' && (window.__reclamationTiles || window.__reclamationTilesOffline)) {
      const key = (params && params.z) + '/' + (params && params.x) + '/' + (params && params.y);
      const tile = window.__reclamationTiles && window.__reclamationTiles[key];
      if (tile && tile.b64) return Promise.resolve({ ok: true, result: tile });
      const reason = window.__reclamationTilesOffline ? 'offline' : 'missing';
      return Promise.resolve({ ok: true, result: { b64: null, reason: reason } });
    }
    if (method === 'pick_photo') {
      const picked = fixture.picked || {};
      return Promise.resolve({ ok: true, result: { picked: true, name: picked.name || 'meadow.jpg', located: true, src: picked.src || 'photos/meadow.jpg' } });
    }
    if (method === 'clear_photo') return Promise.resolve({ ok: true, result: { cleared: true } });
    if (method === 'save_pending_photo') return Promise.resolve({ ok: true, result: { eid: 'photo-new', sha256: 'abc' } });
    if (method === 'parse_place') return Promise.resolve({ ok: true, result: fixturePlace(params && params.text) });
    if (method === 'set_field' && fixture.screen) {
      const row = (fixture.screen.projects || []).find((p) => p.eid === params.eid);
      if (row) {
        if (params.field === 'lat') row.lat = params.value;
        else if (params.field === 'lon') row.lon = params.value;
        else if (params.field === 'location_text') row.location_text = params.value;
        else if (params.field === 'land_manager') row.land_manager = params.value;
        const placed = (row.location_text && String(row.location_text).trim()) || (typeof row.lat === 'number' && typeof row.lon === 'number');
        if (placed && row.fill) row.fill = row.fill.filter((item) => item !== 'Add the location');
      }
      return Promise.resolve({ ok: true, result: {} });
    }
    return Promise.resolve({ ok: true, result: { eid: 'made-' + (params && params.entity || 'x') } });
  }

  function fixturePlace(text) {
    const t = String(text || '').trim();
    const letters = t.replace(/[NSEWnesw]/g, '');
    if (!t || (/[A-Za-z]/.test(letters) && t.indexOf('°') < 0 && t.indexOf('\'') < 0)) {
      return { kind: 'address' };
    }
    const dec = t.split(/[, ]+/).filter(Boolean);
    if (dec.length === 2 && dec.every((n) => /^-?\d+(\.\d+)?$/.test(n))) {
      return { kind: 'coordinates', lat: Number(dec[0]), lon: Number(dec[1]) };
    }
    if (t.indexOf('°') >= 0) return { kind: 'coordinates', lat: 43.0515277778, lon: -106.592833333 };
    return { kind: 'address' };
  }

  if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', (event) => {
      let data = event.data;
      if (typeof data === 'string') {
        try { data = JSON.parse(data); } catch (e) { return; }
      }
      const resolve = waiters.get(data.id);
      if (resolve) {
        waiters.delete(data.id);
        resolve(data);
      }
    });
  }

  function parseHash() {
    const h = (location.hash || '#home').replace('#', '') || 'home';
    const slash = h.indexOf('/');
    const v = slash === -1 ? h : h.slice(0, slash);
    const id = slash === -1 ? '' : h.slice(slash + 1);
    if (v === 'new') {
      sheet = 'new';
      view = 'home';
      focusSheet = true;
    } else {
      view = v || 'home';
      if (sheet === 'new') sheet = null;
    }
    if (id) pid = id;
    notice = null;
  }

  function projects() {
    const q = search.trim().toLowerCase();
    const all = (model && model.projects) || [];
    if (!q) return all;
    return all.filter((p) => (p.name + ' ' + (p.site || '')).toLowerCase().includes(q));
  }

  function findProject() {
    return ((model && model.projects) || []).find((p) => p.eid === pid) || null;
  }

  function sidebar() {
    const nav = [['home', 'Home', 'home'], ['coming', 'Coming up', 'cal'], ['photos', 'Photos', 'photo'], ['settings', 'Settings', 'gear']];
    const projs = projects().map((p) => `<a class="proj ${view === 'project' && pid === p.eid ? 'on' : ''}" href="#project/${esc(p.eid)}" title="${esc(p.name)}">${photoMarkup(p, 'thumb')}<span class="lbl">${esc(p.name)}</span></a>`).join('');
    const sync = (model && model.sync) || { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' };
    return `<aside class="side ${folded ? 'folded' : ''} ${menuOpen ? 'open' : ''}" aria-label="Sidebar">
  <div class="side-top"><span class="brand lbl">Reclamation</span>
   <button class="btn quiet iconbtn foldbtn" data-act="fold" aria-label="${folded ? 'Open sidebar' : 'Fold sidebar'}" title="${folded ? 'Open sidebar' : 'Fold sidebar'}">${ic(folded ? 'unfold' : 'fold')}</button>
   <button class="btn quiet iconbtn closebtn" data-act="menu" aria-label="Close menu">${ic('x')}</button></div>
  <label class="search">${ic('search')}<input type="search" data-field="q" placeholder="Search projects" aria-label="Search projects" value="${esc(search)}"></label>
  <button class="btn quiet nav-search" data-act="unfold" aria-label="Search" title="Search">${ic('search')}<span class="lbl">Search</span></button>
  <nav class="nav">${nav.map(([v, l, i]) => `<a href="#${v}" class="${view === v ? 'on' : ''}" title="${l}">${ic(i)}<span class="lbl">${l}</span></a>`).join('')}</nav>
  <div class="side-h lbl">Projects</div>
  <div class="projs">${projs}<a class="proj add" href="#new" title="New project">${ic('plus')}<span class="lbl">New project</span></a></div>
  <div class="sync">${status(sync.kind, sync.word)}<span class="lbl sec">${esc(sync.detail)}</span></div>
 </aside>`;
  }

  function topbar(title, crumb) {
    const homeBtn = view === 'home' && (model.projects || []).length
      ? `<a class="btn main" href="#new" aria-label="New project">${ic('plus')}<span>New project</span></a>` : '';
    return `<header class="top"><button class="btn quiet iconbtn menubtn" data-act="menu" aria-label="Open menu">${ic('menu')}</button>
  <div class="crumbs">${crumb ? `<a class="btn quiet crumb" href="#home"><span>Home</span></a><span class="sep sec" aria-hidden="true">›</span>` : ''}<h1>${esc(title)}</h1></div>
  <div class="top-act">${homeBtn}</div></header>`;
  }

  function scheduled(p) {
    return !!(p && p.when);
  }

  function tile(p) {
    const when = scheduled(p) ? esc(p.when) : 'No date yet';
    const st = scheduled(p) ? status(p.status || 'ok') : '';
    return `<a class="tile" href="#project/${esc(p.eid)}">${photoMarkup(p)}
   <div class="t-name strip"><b class="t-title">${esc(p.name)}</b><span class="sec">${esc(p.site || '')}</span></div>
   <div class="t-body"><div class="t-phase">${phaseLine(p.phase, p.phase_name)}${bar(p.phase || 0)}</div>
   <div class="t-next"><div><div class="sec">${esc(p.next || '')}</div><b class="t-when">${when}</b></div>${st}</div>
   <div class="sec t-upd">${esc(p.updated || '')}</div></div></a>`;
  }

  function needsBlock() {
    const items = (model.needs || []).filter((n) => {
      const q = search.trim().toLowerCase();
      if (!q) return true;
      return (n.project_name + ' ' + n.what).toLowerCase().includes(q);
    });
    if (!items.length) return '';
    const html = items.map((n) => `<a class="need" href="#project/${esc(n.project_eid)}">${status(n.status)}<span class="n-what"><b>${esc(n.what)}</b><span class="sec">${esc(n.project_name)} · ${esc(n.when)}</span></span>${ic('chev', 'chev')}</a>`).join('');
    return `<section class="needs" aria-labelledby="needs-h"><div class="needs-h"><h2 id="needs-h">Needs you</h2><a class="btn quiet seeall" href="#coming"><span>See all</span>${ic('chev')}</a></div><div class="needs-list">${html}</div></section>`;
  }

  function newTile(big) {
    return `<a class="tile newtile ${big ? 'big' : ''}" href="#new">${ic('plus', 'plusbig')}<b>${big ? 'Add your first project' : 'New project'}</b><span class="sec">${big ? 'A name and a photo is all you need. Fill in the rest later.' : 'Add a name and a photo. Fill in the rest later.'}</span></a>`;
  }

  function home() {
    if (loadState === 'loading') {
      return `${topbar('Home')}<main class="page-main"><div class="loading-line">${ic('load', 'spin')}<b>Loading your projects</b></div>
   <div class="needs skel-needs"><div class="skel sk-h"></div><div class="skel sk-row"></div><div class="skel sk-row"></div></div>
   <div class="tiles">${[1, 2, 3, 4].map(() => `<div class="tile sk-tile"><div class="skel sk-photo"></div><div class="t-body"><div class="skel sk-line"></div><div class="skel sk-line short"></div></div></div>`).join('')}</div></main>`;
    }
    if (loadState === 'error') {
      return `${topbar('Home')}<main class="page-main"><div class="notice" role="alert">${status('late', 'Could not open your projects')}</div>
   <div class="notice-body"><p>The project list on this device did not open. Nothing was lost. Your changes are kept on this device.</p>
   <div class="row-btns"><button class="btn main" data-act="retry">${ic('sync')}<span>Try again</span></button><a class="btn" href="#settings">${ic('gear')}<span>Open settings</span></a></div></div></main>`;
    }
    if (!(model.projects || []).length) {
      return `${topbar('Home')}<main class="page-main"><p class="lead sec">Your projects will show here as big tiles, with what needs you at the top.</p><div class="tiles empty">${newTile(true)}</div></main>`;
    }
    const list = projects();
    const tiles = `<div class="tiles">${list.map(tile).join('')}${search.trim() ? '' : newTile(false)}</div>`;
    const emptySearch = list.length ? '' : '<p class="sec">No projects match.</p>';
    return `${topbar('Home')}<main class="page-main">${needsBlock()}${emptySearch}${tiles}</main>`;
  }

  function phaseStrip(p) {
    return `<ol class="phases">${PHASES.map((n, i) => {
      const state = i < p.phase ? 'past' : i === p.phase ? 'now' : 'future';
      const name = `Phase ${i + 1} of 9, ${n}${i === p.phase ? ', current' : ''}`;
      return `<li class="${state}" role="button" tabindex="0" data-act="phase" data-phase="${i}" aria-label="${esc(name)}">${i < p.phase ? ic('done') : i === p.phase ? ic('pin') : '<span class="dot" aria-hidden="true"></span>'}<span>${n}</span>${i === p.phase ? '<span class="visually-hidden">current phase</span>' : ''}</li>`;
    }).join('')}</ol>`;
  }

  function pairList(p) {
    if (!p || !Array.isArray(p.pairs)) return [];
    return p.pairs.filter((pair) => pair && pair.eid && pair.legacy !== true);
  }

  function pairWhen(side, word) {
    if (!side) return esc(word);
    return `${esc(word)} · ${esc(side.when || 'Photo date')}`;
  }

  function projectPhotos(p) {
    const out = [];
    ((p && p.groups) || []).forEach((g) => {
      (g.photos || []).forEach((ph) => {
        if (ph && ph.eid) out.push(ph);
      });
    });
    return out;
  }

  function findPhoto(eid) {
    if (!eid) return null;
    return projectPhotos(findProject()).find((ph) => ph.eid === eid) || null;
  }

  function pickOf(side) {
    return side === 'after' ? pairPickAfter : pairPickBefore;
  }

  function setPick(side, pick) {
    if (side === 'after') pairPickAfter = pick;
    else pairPickBefore = pick;
  }

  function clearPairPicks() {
    pairPickBefore = null;
    pairPickAfter = null;
    pairLabelDraft = '';
  }

  function rememberLabel() {
    if (pairMode === 'edit') return;
    const el = document.querySelector('.sheet [data-field="label"]');
    if (el) pairLabelDraft = el.value;
  }

  function pairLayer(side, which, eid) {
    const name = which === 'After' ? 'after' : 'before';
    if (side && photoSha(side)) return sceneOf(side);
    return `<button type="button" class="pair-missing" data-act="pair-photo" data-pair="${esc(eid)}" data-side="${name}">Add the ${name} photo</button>`;
  }

  function pairStage(pair, suffix) {
    const eid = pair.eid || '';
    const id = 'ba-' + (eid || 'new') + (suffix || '');
    return `<div class="ba" style="--cut:50%"><div class="layer photo">${pairLayer(pair.before, 'Before', eid)}</div><div class="layer photo after">${pairLayer(pair.after, 'After', eid)}</div><div class="handle"></div></div>
  <div class="ba-labels strip"><b>${pairWhen(pair.before, 'Before')}</b><b>${pairWhen(pair.after, 'After')}</b></div>
  <label class="visually-hidden" for="${esc(id)}">Drag to compare before and after</label><input id="${esc(id)}" type="range" min="0" max="100" value="50" data-act="ba">`;
  }

  function pairBlock(pair) {
    const eid = pair.eid || '';
    const heading = pair.label ? `<h3 class="grp-h">${esc(pair.label)}</h3>` : '';
    const beforeBtn = pair.before ? 'Change before photo' : 'Choose before photo';
    const afterBtn = pair.after ? 'Change after photo' : 'Choose after photo';
    return `<div class="pair" data-pair="${esc(eid)}">
  ${heading}${pairStage(pair, '')}
  <div class="pair-actions"><button class="btn" data-act="view-pair" data-pair="${esc(eid)}">${ic('photo')}<span>View larger</span></button><button class="btn" data-act="edit-pair" data-pair="${esc(eid)}">${ic('note')}<span>Edit label</span></button><button class="btn" data-act="pair-photo" data-pair="${esc(eid)}" data-side="before">${ic('photo')}<span>${beforeBtn}</span></button><button class="btn" data-act="pair-photo" data-pair="${esc(eid)}" data-side="after">${ic('photo')}<span>${afterBtn}</span></button><button class="btn quiet" data-act="remove-pair" data-pair="${esc(eid)}">${ic('x')}<span>Remove</span></button></div></div>`;
  }

  function timeline(p) {
    const groups = p.groups || [];
    const groupHtml = groups.map((g) => `<h3 class="grp-h">${esc(g.phase_name)} <span class="sec">· ${esc(g.label)}</span></h3><div class="thumbs">${(g.photos || []).map((ph) => `<figure><button type="button" class="shot" data-act="preview-photo" data-photo="${esc(ph.eid || '')}" aria-label="View photo">${photoMarkup(ph)}</button><figcaption class="strip"><b>${esc(ph.when || 'Photo date')}</b><button class="btn quiet cap" data-act="caption" data-photo="${esc(ph.eid || '')}">${ic('note')}<span>${ph.caption ? esc(ph.caption) : 'Add caption'}</span></button></figcaption></figure>`).join('')}</div>`).join('');
    const pairs = pairList(p).map((pair) => pairBlock(pair)).join('');
    const emptyPairs = pairs ? '' : '<p class="sec">Add a pair when you want to compare two photos.</p>';
    const compare = `<div class="compare"><div class="card-h"><h3 class="grp-h">Before and after</h3><button class="btn" data-act="add-pair">${ic('plus')}<span>Add a pair</span></button></div>
  <div class="pairs">${pairs}${emptyPairs}</div></div>`;
    const empty = !groups.length ? '<p class="sec">Photos you add will show here, grouped by phase.</p>' : '';
    return `<section class="card timeline"><div class="card-h"><h2>Photo timeline</h2><button class="btn" data-act="add-photo">${ic('camera')}<span>Add photo</span></button></div>
  ${empty}${groupHtml}${compare}</section>`;
  }

  const MAP_GROUND = `<rect width="400" height="200" fill="var(--card)"/><g fill="none" stroke="var(--hair)" stroke-width="2"><path d="M-10 40 C80 20 160 70 260 40 S380 30 420 50"/><path d="M-10 90 C70 70 170 120 270 90 S370 80 420 100"/><path d="M-10 140 C90 120 180 170 280 140 S380 130 420 150"/></g><path d="M0 170 C120 150 220 185 400 160" stroke="var(--line)" stroke-width="5" fill="none"/>`;
  const MAP_PIN = `<g transform="translate(200 98)"><path d="M0 0 C-14 -20 -18 -28 -18 -36 A18 18 0 0 1 18 -36 C18 -28 14 -20 0 0Z" fill="var(--late)"/><circle cy="-36" r="6" fill="var(--card)"/></g>`;

  function mapCard(p) {
    const has = typeof p.lat === 'number' && typeof p.lon === 'number';
    const typed = p.location_text || '';
    const cap = has ? (typed || 'Tap the map to move the pin') : 'From the first photo, or tap to set it by hand';
    const attrs = has ? ` data-lat="${p.lat}" data-lon="${p.lon}"` : '';
    const tapAttr = has && !typed ? ' data-tap="1"' : '';
    const label = has ? 'Map with one pin at the site' : 'Map';
    return `<section class="card mapc"><div class="card-h"><h2>Map</h2><button class="btn" data-act="directions">${ic('route')}<span>Directions</span></button></div>
  <div class="map" tabindex="0" role="img" aria-label="${label}"${attrs}><svg viewBox="0 0 400 200" preserveAspectRatio="xMidYMid slice">${MAP_GROUND}${has ? MAP_PIN : ''}</svg></div>
  <div class="map-cap"><span>${ic('pin')}<b>Site location</b></span><span class="sec"${tapAttr}>${esc(cap)}</span></div></section>`;
  }

  function details(p) {
    const approvals = (p.approvals || []).map((a) => `<div class="det-row"><b>${esc(a.title)}</b>${a.issuer ? `<span class="sec">${esc(a.issuer)}</span>` : ''}${status(a.kind || 'info', a.status || 'Waiting')}${a.needed_by ? `<span class="sec">${esc(showDate(a.needed_by))}</span>` : ''}</div>`).join('');
    const bond = p.bond || {};
    const bondBits = [];
    if (bond.holder) bondBits.push(`<b>${esc(bond.holder)}</b>`);
    if (bond.type) bondBits.push(`<span class="sec">${esc(bond.type)}</span>`);
    if (p.bond_word) bondBits.push(status(p.bond_kind || 'info', p.bond_word));
    if (bond.amount) bondBits.push(`<b>${esc(bond.amount)}</b>`);
    if (bond.posted) bondBits.push(`<span class="sec">${esc(showDate(bond.posted))}</span>`);
    const bondRow = bondBits.length ? `<div class="det-row">${bondBits.join('')}</div>` : '';
    const people = (p.people || []).map((n) => `<div class="det-row"><b>${esc(n.role)}</b><span class="sec">${esc(n.name)}</span></div>`).join('');
    const notes = (p.notes || []).map((n) => `<div class="det-row"><b>${esc(n.title || 'Note')}</b><span class="sec">${esc(n.when || n.body || '')}</span></div>`).join('');
    const blocks = [
      ['Approvals', approvals, 'Add the permit date', 'approval'],
      ['Cleanup bond', bondRow, 'Add the bond details', 'bond'],
      ['People and equipment', people, 'Add a person or machine', 'person'],
      ['Notes', notes, 'Add a note', 'note'],
    ];
    return `<section class="card det"><h2>Details</h2>${blocks.map((b, i) => `<details ${i === 0 ? 'open' : ''}><summary class="btn quiet sum"><b>${b[0]}</b>${ic('chev', 'chev')}</summary>
  <div class="det-body">${b[1]}<button class="btn prompt" data-act="prompt" data-prompt="${b[3]}">${ic('plus')}<span>${b[2]}</span></button></div></details>`).join('')}</section>`;
  }

  function whatsNext(p) {
    const hasDate = scheduled(p);
    const late = hasDate && p.status === 'late';
    const when = hasDate ? esc(p.when) : 'No date yet';
    const st = hasDate ? status(p.status || 'ok') : '';
    const fills = (p.fill || []).map((label) => `<li><button class="btn prompt" data-act="prompt" data-prompt="${promptId(label)}">${ic('plus')}<span>${esc(label)}</span></button></li>`).join('');
    const done = p.mark_done ? `<button class="btn main next-done" data-act="mark-done">${ic('done')}<span>Mark done</span></button>` : '';
    return `<section class="card next ${late ? 'is-late' : ''}"><div class="card-h"><h2>What's next</h2>${st}</div>
  <div class="next-main"><div><div class="sec">${esc(p.next || '')}</div><div class="big-date">${when}</div><div class="sec">${esc(p.left || '')}</div></div>
  ${done}</div>
  <ul class="fill"><li><b>Fill in when you're ready</b></li>${fills}</ul></section>`;
  }

  function promptId(label) {
    if (label.indexOf('location') >= 0) return 'location';
    if (label.indexOf('land') >= 0) return 'land';
    if (label.indexOf('permit') >= 0 || label.indexOf('approval') >= 0) return 'approval';
    if (label.indexOf('bond') >= 0) return 'bond';
    return 'dates';
  }

  function projectPage() {
    const p = findProject();
    const title = p ? p.name : 'Project';
    if (loadState === 'loading') return `${topbar(title, true)}<main class="page-main"><div class="loading-line">${ic('load', 'spin')}<b>Loading this project</b></div><div class="skel sk-hero"></div></main>`;
    if (loadState === 'error' || !p) {
      return `${topbar(title, true)}<main class="page-main"><div class="notice" role="alert">${status('late', 'Could not open this project')}</div><div class="notice-body"><p>Nothing was lost. Try again, or go back to Home.</p><div class="row-btns"><button class="btn main" data-act="retry">${ic('sync')}<span>Try again</span></button><a class="btn" href="#home">${ic('home')}<span>Back to Home</span></a></div></div></main>`;
    }
    const site = p.site ? `${esc(p.site)} · ` : '';
    const hero = `<section class="hero">${photoMarkup(p, 'hero-photo')}<div class="hero-strip strip"><div><h2 class="pname">${esc(p.name)}</h2><span class="sec">${site}${esc(p.updated || '')}</span></div><div class="hero-ph"><b>${esc(p.phase_name)}</b><span class="sec">Phase ${p.phase + 1} of 9</span></div></div></section>`;
    const bottom = `<nav class="bottombar" aria-label="Quick updates"><button class="btn" data-act="add-photo">${ic('camera')}<span>Add photo</span></button><button class="btn main" data-act="mark-done">${ic('done')}<span>Mark done</span></button><button class="btn" data-act="prompt" data-prompt="note">${ic('note')}<span>Add note</span></button></nav>`;
    const body = `${hero}${phaseStrip(p)}<div class="proj-split"><div class="col">${whatsNext(p)}</div><div class="col">${mapCard(p)}</div></div>${timeline(p)}${details(p)}`;
    const note = notice ? `<div class="notice okay" role="status"><p>${esc(notice)}</p></div>` : '';
    return `${topbar(p.name, true)}<main class="page-main project">${note}${body}</main>${bottom}`;
  }

  function coming() {
    if (loadState === 'loading') return `${topbar('Coming up')}<main class="page-main"><div class="loading-line">${ic('load', 'spin')}<b>Loading your projects</b></div></main>`;
    if (loadState === 'error') return home().replace('Home', 'Coming up');
    const c = model.coming || { overdue: [], week: [], later: [] };
    const grp = [['Overdue', 'late', c.overdue || []], ['This week', 'soon', c.week || []], ['Later', 'info', c.later || []]];
    if (!grp.some((g) => g[2].length)) {
      return `${topbar('Coming up')}<main class="page-main"><div class="notice okay">${status('ok', 'Nothing coming up')}</div></main>`;
    }
    return `${topbar('Coming up')}<main class="page-main">${grp.filter((g) => g[2].length).map(([h, k, its]) => `<section class="card cu"><h2>${status(k, h)}</h2>${its.map((n) => `<a class="need" href="#project/${esc(n.project_eid)}"><span class="n-what"><b>${esc(n.what)}</b><span class="sec">${esc(n.project_name)} · ${esc(n.when)}</span></span>${ic('chev', 'chev')}</a>`).join('')}</section>`).join('')}</main>`;
  }

  function photosPage() {
    if (loadState === 'loading') return `${topbar('Photos')}<main class="page-main"><div class="loading-line">${ic('load', 'spin')}<b>Loading your projects</b></div></main>`;
    const cards = model.photo_cards || [];
    if (!cards.length) return `${topbar('Photos')}<main class="page-main"><p class="lead sec">Photos you add to a project will show here.</p></main>`;
    return `${topbar('Photos')}<main class="page-main"><div class="thumbs all">${cards.map((p) => `<figure data-href="#project/${esc(p.project_eid)}">${photoMarkup(p)}<figcaption class="strip"><b>${esc(p.name)}</b><span class="sec">${esc(p.when || 'Photo date')}</span></figcaption></figure>`).join('')}</div></main>`;
  }

  function settings() {
    const sync = (model && model.sync) || { kind: 'info', word: 'Not set up yet', detail: 'Sync will be set up later' };
    const storage = (model && model.storage) || 'Under 1 KB on this device';
    const version = model && model.version ? 'Version ' + model.version : '';
    return `${topbar('Settings')}<main class="page-main set">
  <section class="card"><h2>Sync</h2><div class="set-row">${status(sync.kind, sync.word)}<span class="sec">${esc(sync.detail)}</span></div></section>
  <section class="card"><h2>Storage on this device</h2><div class="set-row"><b>Photos and projects</b><span class="sec">${esc(storage)}</span></div></section>
  <section class="card"><h2>About</h2><div class="set-row"><b>Reclamation</b><span class="sec">${esc(version)}</span></div></section></main>`;
  }

  function photoSlot() {
    const hint = '<span class="sec">The location is read from the photo if it has one.</span>';
    if (!pendingPhoto) {
      return `<div class="field" data-photo-slot><b>Photo</b><div class="row"><button class="btn" type="button" data-act="pick">${ic('camera')}<span>Take photo</span></button><button class="btn" type="button" data-act="pick">${ic('photo')}<span>Choose photo</span></button></div>
  ${hint}</div>`;
    }
    const found = pendingPhoto.located ? '<span class="sec">Location found in the photo.</span>' : '';
    const preview = pendingPhoto.src ? `<div class="tile"><span class="photo"><svg viewBox="0 0 400 225" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Site photo"><image href="${esc(pendingPhoto.src)}" width="400" height="225" preserveAspectRatio="xMidYMid slice"/></svg></span><div class="t-name strip"><b>${esc(pendingPhoto.name || 'Photo')}</b></div></div>` : `<span class="sec">${esc(pendingPhoto.name || 'Photo')}</span>`;
    return `<div class="field" data-photo-slot><b>Photo</b>${preview}
  ${found}<div class="row"><button class="btn" type="button" data-act="pick">${ic('photo')}<span>Change photo</span></button><button class="btn quiet" type="button" data-act="clear-photo">${ic('x')}<span>Remove</span></button></div>
  ${hint}</div>`;
  }

  function rememberPhoto(result) {
    const src = result && result.src ? result.src + (String(result.src).indexOf('?') >= 0 ? '&' : '?') + 'v=' + Date.now() : '';
    pendingPhoto = { name: (result && result.name) || 'Photo', located: !!(result && result.located), src };
    if (sheet === 'pair-label' || sheet === 'pair-photo') {
      rebuildSheet = true;
      render();
      return;
    }
    const slot = document.querySelector('.sheet [data-photo-slot]');
    if (slot && sheet === 'new') slot.outerHTML = photoSlot();
    else render();
  }

  function photoChoices(side, showLabel) {
    const word = side === 'after' ? 'After' : 'Before';
    const photos = projectPhotos(findProject());
    const pick = pickOf(side);
    const selected = pick && pick.kind === 'eid' ? pick.eid : '';
    const thumbs = photos.map((ph) => {
      const on = ph.eid === selected;
      const cap = ph.caption || ph.when || 'Photo';
      return `<button type="button" class="pick-photo${on ? ' on' : ''}" data-act="choose-photo" data-side="${side}" data-photo="${esc(ph.eid)}" aria-pressed="${on ? 'true' : 'false'}"><span class="pick-thumb">${photoMarkup(ph, 'thumb')}</span><span class="sec">${esc(cap)}</span></button>`;
    }).join('');
    const none = photos.length ? '' : '<p class="sec">No photos in this project yet.</p>';
    let uploaded = '';
    if (pick && pick.kind === 'pending' && pendingPhoto) {
      const preview = pendingPhoto.src
        ? `<span class="photo"><svg viewBox="0 0 400 225" preserveAspectRatio="xMidYMid slice" role="img" aria-label="New photo"><image href="${esc(pendingPhoto.src)}" width="400" height="225" preserveAspectRatio="xMidYMid slice"/></svg></span>`
        : '';
      uploaded = `<div class="pick-pending">${preview}<div><b>Selected</b><span class="sec">${esc(pendingPhoto.name || 'New photo')}</span></div></div>`;
    }
    const heading = showLabel ? `<b>${word} photo</b>` : '';
    const hint = `<span class="sec">${showLabel ? 'Optional. ' : ''}Pick a photo already in this project, or upload a new one.</span>`;
    return `<div class="pick-block"><div class="pick-h">${heading}${hint}</div><div class="pick-grid">${thumbs}</div>${none}${uploaded}<div class="row"><button class="btn" type="button" data-act="pick" data-side="${side}">${ic('photo')}<span>Upload a new photo</span></button></div></div>`;
  }

  function field(label, name, placeholder, type) {
    return `<label class="field"><b>${label}</b><input type="${type || 'text'}" data-field="${name}" placeholder="${esc(placeholder || '')}"></label>`;
  }

  function dateField(label, name) {
    return `<label class="field"><b>${label}</b><input type="date" data-field="${name}"></label>`;
  }

  function showDate(text) {
    const raw = String(text || '').trim();
    const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    const iso = /^(\d{4})-(\d{2})-(\d{2})$/.exec(raw);
    const us = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(raw);
    let y = 0;
    let mo = 0;
    let d = 0;
    if (iso) {
      y = +iso[1];
      mo = +iso[2];
      d = +iso[3];
    } else if (us) {
      mo = +us[1];
      d = +us[2];
      y = +us[3];
    } else {
      return raw;
    }
    if (mo < 1 || mo > 12 || d < 1 || d > 31) return raw;
    const check = new Date(y, mo - 1, d);
    if (check.getFullYear() !== y || check.getMonth() !== mo - 1 || check.getDate() !== d) return raw;
    return months[mo - 1] + ' ' + d + ', ' + y;
  }

  function sheetHtml() {
    if (!sheet) return '';
    const err = sheetError ? sheetNotice(sheetError) : '';
    let body = '';
    let title = 'New project';
    if (sheet === 'new') {
      title = 'New project';
      body = `${field('Project name', 'name', 'Type a name')}
  ${photoSlot()}${err}
  <div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="create">${ic('plus')}<span>Create</span></button></div>`;
    } else if (sheet === 'note') {
      title = 'Add a note';
      body = `${field('Note', 'body', 'Write a note')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'caption') {
      title = 'Add caption';
      body = `${field('Caption', 'caption', 'What is in this photo')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'land') {
      title = 'Land manager';
      body = `${field('Land manager', 'land_manager', 'Who manages this land')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'dates') {
      title = 'Key date';
      body = `${field('What is due', 'title', 'For example, Next study due')}${dateField('Date', 'date')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'location') {
      title = 'Location';
      const p = findProject();
      const preset = p && p.location_text ? p.location_text : (p && typeof p.lat === 'number' ? `${p.lat}, ${p.lon}` : '');
      body = `<label class="field"><b>Address or coordinates</b><input type="text" data-field="where" placeholder="For example, 39.74, -105.00" value="${esc(preset)}"></label><span class="sec">Paste from Google Maps, or type two numbers like 43.05, -106.59.</span>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'bond') {
      title = 'Cleanup bond';
      body = `${field('Who holds the bond', 'bond_holder', '')}${field('Bond type', 'bond_type', '')}${field('Amount', 'bond_amount', 'Type what is written down')}${dateField('Date posted', 'bond_posted')}<span class="sec">The amount is kept exactly as you type it. Nothing is calculated.</span>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'person') {
      title = 'Person or machine';
      body = `${field('Role', 'role', 'For example, Operator')}${field('Name', 'name', '')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'approval') {
      title = 'Approval';
      body = `${field('Approval name', 'title', 'For example, Permit to drill')}${field('Who issues it', 'issuer', '')}${dateField('Date needed', 'needed_by')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'pair-label') {
      const current = pairMode === 'edit' ? ((findPair(pairEid) || {}).label || '') : pairLabelDraft;
      title = pairMode === 'edit' ? 'Edit label' : 'Add a pair';
      const action = pairMode === 'edit' ? 'Save' : 'Add a pair';
      const picks = pairMode === 'edit' ? '' : `${photoChoices('before', true)}${photoChoices('after', true)}`;
      body = `<label class="field"><b>Label</b><input type="text" data-field="label" placeholder="For example, North pad slope" value="${esc(current)}"></label><span class="sec">Optional. A short name for this pair.</span>${picks}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>${action}</span></button></div>`;
    } else if (sheet === 'pair-photo') {
      title = pairSide === 'after' ? 'After photo' : 'Before photo';
      body = `${photoChoices(pairSide, false)}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'photo-preview') {
      const ph = findPhoto(previewEid) || {};
      title = 'Photo';
      const cap = ph.caption ? `<b>${esc(ph.caption)}</b>` : '';
      const when = ph.when ? `<span class="sec">${esc(ph.when)}</span>` : '';
      body = `<div class="preview-photo">${photoMarkup(ph)}</div><div class="preview-cap">${cap}${when}</div><div class="end"><button class="btn" type="button" data-act="close-sheet">Close</button><button class="btn main" type="button" data-act="caption" data-photo="${esc(previewEid)}">${ic('note')}<span>${ph.caption ? 'Edit caption' : 'Add caption'}</span></button></div>`;
    } else if (sheet === 'pair-view') {
      const pair = findPair(pairEid) || { eid: pairEid, label: '', before: null, after: null };
      title = pair.label || 'Before and after';
      body = `<div class="pair pair-large">${pairStage(pair, '-lg')}</div><div class="end"><button class="btn main" type="button" data-act="close-sheet">Close</button></div>`;
    } else if (sheet === 'remove-pair') {
      const pair = findPair(pairEid);
      const label = pair && pair.label ? pair.label : '';
      title = label ? `Remove ${esc(label)}?` : 'Remove this pair?';
      body = `<p>This takes the pair off the project. The photos stay in the timeline.</p>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="confirm-remove-pair">${ic('x')}<span>Remove</span></button></div>`;
    } else if (sheet === 'move') {
      const p = findProject();
      const dest = PHASES[moveTo] || '';
      const back = p && moveTo < p.phase;
      title = `Move ${p ? p.name : 'this project'} to ${dest}?`;
      const note = back ? '<p>This moves the project back to an earlier phase.</p>' : '';
      body = `${note}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="confirm-phase">${ic('done')}<span>Move to ${esc(dest)}</span></button></div>`;
    }
    const wide = (sheet === 'pair-label' && pairMode !== 'edit') || sheet === 'pair-photo' || sheet === 'pair-view' || sheet === 'photo-preview';
    return `<div class="scrim" data-kind="${esc(sheet)}" data-act="close-sheet-bg"><div class="sheet${wide ? ' wide' : ''}" role="dialog" aria-modal="true" aria-labelledby="qc-h">
  <div class="card-h"><h2 id="qc-h">${title}</h2><button class="btn quiet iconbtn" type="button" data-act="close-sheet" aria-label="Close">${ic('x')}</button></div>
  ${body}</div></div>`;
  }

  function snapshotFocus() {
    const el = document.activeElement;
    if (!el || !el.getAttribute || !el.closest || !el.closest('#app')) return null;
    const field = el.getAttribute('data-field');
    if (!field) return null;
    return {
      field,
      start: typeof el.selectionStart === 'number' ? el.selectionStart : null,
      end: typeof el.selectionEnd === 'number' ? el.selectionEnd : null,
    };
  }

  function snapshotScroll() {
    const side = document.querySelector('.side');
    const main = document.querySelector('.page-main');
    return {
      y: window.scrollY || document.documentElement.scrollTop || 0,
      side: side ? side.scrollTop : 0,
      main: main ? main.scrollTop : 0,
    };
  }

  function restoreFocus(focus) {
    if (!focus || !focus.field) return false;
    const el = document.querySelector('[data-field="' + focus.field.replace(/"/g, '') + '"]');
    if (!el) return false;
    el.focus();
    if (focus.start != null && el.setSelectionRange) {
      const end = focus.end == null ? focus.start : focus.end;
      try { el.setSelectionRange(focus.start, end); } catch (err) { /* number inputs have no caret */ }
    }
    return true;
  }

  function bindPhotoFallback() {
    document.querySelectorAll('image[data-full]').forEach((node) => {
      node.addEventListener('error', () => {
        const full = node.getAttribute('data-full');
        if (!full || node.getAttribute('href') === full) return;
        node.setAttribute('href', full);
      });
    });
  }

  function render() {
    const focus = snapshotFocus();
    const scroll = snapshotScroll();
    const app = document.getElementById('app');
    const scrim = app.querySelector('.scrim');
    const keepSheet = !rebuildSheet && !!(sheet && scrim && scrim.getAttribute('data-kind') === sheet);
    rebuildSheet = false;
    if (keepSheet) scrim.remove();
    const pages = { home, project: projectPage, coming, photos: photosPage, settings };
    const page = pages[view] || home;
    app.innerHTML = `<div class="app view-${view}">${sidebar()}<div class="content">${page()}</div>${menuOpen ? '<div class="menu-scrim" data-act="menu"></div>' : ''}</div>${keepSheet ? '' : sheetHtml()}${toast ? `<div class="toast" role="status">${status('done', toast)}<button class="btn quiet" data-act="undo">Undo</button></div>` : ''}`;
    if (keepSheet) {
      const toastEl = app.querySelector('.toast');
      if (toastEl) app.insertBefore(scrim, toastEl);
      else app.appendChild(scrim);
    }
    window.scrollTo(0, scroll.y);
    const side = document.querySelector('.side');
    if (side) side.scrollTop = scroll.side;
    const main = document.querySelector('.page-main');
    if (main) main.scrollTop = scroll.main;
    const ph = document.querySelector('.phases');
    const now = ph && ph.querySelector('.now');
    if (ph && now && ph.scrollWidth > ph.clientWidth) ph.scrollLeft = now.offsetLeft - ph.offsetLeft - 60;
    const kept = restoreFocus(focus);
    if (!kept && searchFocused) {
      const input = document.querySelector('.search input');
      if (input) {
        input.focus();
        const end = input.value.length;
        input.setSelectionRange(end, end);
      }
    } else if (!kept && focusSheet) {
      const input = document.querySelector('.sheet input');
      const mainBtn = document.querySelector('.sheet .btn.main');
      if (input && input.type !== 'range') input.focus();
      else if (sheet === 'pair-photo') {
        const pick = document.querySelector('.sheet [data-act="pick"]');
        if (pick) pick.focus();
        else if (mainBtn) mainBtn.focus();
      } else if ((sheet === 'move' || sheet === 'remove-pair' || sheet === 'photo-preview' || sheet === 'pair-view') && mainBtn) mainBtn.focus();
    }
    searchFocused = false;
    focusSheet = false;
    bindPhotoFallback();
    paintMapIfNeeded();
  }

  function showToast(word, undo) {
    toast = word;
    toastUndo = undo || null;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { toast = null; toastUndo = null; render(); }, 4000);
    render();
  }

  function findPair(eid) {
    const pairs = ((findProject() || {}).pairs) || [];
    if (!eid) return pairs.find((pair) => pair.legacy) || null;
    return pairs.find((pair) => pair.eid === eid) || null;
  }

  async function materializePair(eid) {
    if (eid) return eid;
    const migrated = await rpc('migrate_pairs', {});
    if (!migrated.ok) return '';
    await refresh();
    const stored = (((findProject() || {}).pairs) || []).find((pair) => pair.eid && !pair.legacy);
    return stored ? stored.eid : '';
  }

  async function refresh() {
    await rpc('migrate_pairs', {});
    const res = await rpc('screen', { now_ms: Date.now(), tz_offset_min: tzOff() });
    if (!res || !res.ok) {
      loadState = 'error';
      render();
      return;
    }
    model = res.result || model;
    loadState = 'ready';
    render();
  }

  function val(name) {
    const el = document.querySelector(`[data-field="${name}"]`);
    return el ? el.value.trim() : '';
  }

  function parseDay(text) {
    const iso = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
    const us = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(text);
    let y = 0;
    let mo = 0;
    let d = 0;
    if (iso) {
      y = +iso[1];
      mo = +iso[2];
      d = +iso[3];
    } else if (us) {
      mo = +us[1];
      d = +us[2];
      y = +us[3];
    } else {
      return null;
    }
    if (mo < 1 || mo > 12 || d < 1 || d > 31) return null;
    const check = new Date(y, mo - 1, d);
    if (check.getFullYear() !== y || check.getMonth() !== mo - 1 || check.getDate() !== d) return null;
    return new Date(y, mo - 1, d, 12, 0, 0, 0).getTime();
  }

  function sheetNotice(message) {
    return `<div class="notice" role="alert" data-sheet-error>${status('late', message)}</div>`;
  }

  function showSheetError(message) {
    sheetError = message;
    const box = document.querySelector('.sheet');
    if (!box) { render(); return; }
    const existing = box.querySelector('[data-sheet-error]');
    if (existing) existing.remove();
    const wrap = document.createElement('div');
    wrap.innerHTML = sheetNotice(message);
    const note = wrap.firstElementChild;
    const end = box.querySelector('.end');
    if (end) box.insertBefore(note, end);
    else box.appendChild(note);
  }

  async function createProject() {
    const name = val('name');
    if (!name) {
      showSheetError('Type a name.');
      const input = document.querySelector('.sheet input');
      if (input) input.focus();
      return;
    }
    sheetError = '';
    const made = await rpc('create', {
      entity: 'project',
      fields: { name, phase: 'Planning', site: '', created_ms: Date.now() },
    });
    if (!made.ok) { loadState = 'error'; render(); return; }
    const eid = made.result.eid;
    if (pendingPhoto) {
      await rpc('save_pending_photo', { project_eid: eid, tz_offset_min: tzOff() });
      pendingPhoto = null;
    }
    sheet = null;
    pid = eid;
    view = 'project';
    history.replaceState(null, '', '#project/' + eid);
    showToast('Project created', async () => {
      await rpc('set_field', { entity: 'project', eid, field: '_deleted', value: true });
      view = 'home';
      history.replaceState(null, '', '#home');
      await refresh();
    });
    await refresh();
  }

  async function saveSheet() {
    const p = findProject();
    const eid = p ? p.eid : pid;
    if (sheet === 'note') {
      const body = val('body');
      if (!body) { showSheetError('Write a note.'); return; }
      const made = await rpc('create', { entity: 'note', fields: { project_id: eid, title: 'Note', body, created_ms: Date.now() } });
      sheet = null;
      showToast('Note saved', async () => {
        if (made.ok) await rpc('set_field', { entity: 'note', eid: made.result.eid, field: '_deleted', value: true });
        await refresh();
      });
      await refresh();
      return;
    }
    if (sheet === 'caption') {
      const text = val('caption');
      const photo = sheetPhoto;
      if (!text || !photo) { sheet = null; render(); return; }
      const prev = (((findProject() || {}).groups || []).flatMap((g) => g.photos || []).find((ph) => ph.eid === photo) || {}).caption || '';
      await rpc('set_field', { entity: 'photo', eid: photo, field: 'caption', value: text });
      sheet = null;
      showToast('Caption saved', async () => {
        await rpc('set_field', { entity: 'photo', eid: photo, field: 'caption', value: prev });
        await refresh();
      });
      await refresh();
      return;
    }
    if (sheet === 'land') {
      const text = val('land_manager');
      const prev = p ? p.land_manager || '' : '';
      await rpc('set_field', { entity: 'project', eid, field: 'land_manager', value: text });
      sheet = null;
      showToast('Saved', async () => {
        await rpc('set_field', { entity: 'project', eid, field: 'land_manager', value: prev });
        await refresh();
      });
      await refresh();
      return;
    }
    if (sheet === 'dates') {
      const title = val('title') || 'Key date';
      const due = parseDay(val('date'));
      if (!due) { showSheetError('Use a date like 12/14/2026.'); return; }
      const made = await rpc('create', { entity: 'todo', fields: { project_id: eid, title, due_ms: due } });
      sheet = null;
      showToast('Saved', async () => {
        if (made.ok) await rpc('set_field', { entity: 'todo', eid: made.result.eid, field: '_deleted', value: true });
        await refresh();
      });
      await refresh();
      return;
    }
    if (sheet === 'location') {
      const text = val('where').trim();
      if (!text) { showSheetError('Type an address or two numbers.'); return; }
      const parsed = await rpc('parse_place', { text });
      if (!parsed.ok || !parsed.result) { showSheetError('Type an address or two numbers.'); return; }
      const prevLat = p && typeof p.lat === 'number' ? p.lat : null;
      const prevLon = p && typeof p.lon === 'number' ? p.lon : null;
      const prevText = p && p.location_text ? p.location_text : '';
      if (parsed.result.kind === 'coordinates') {
        const lat = parsed.result.lat;
        const lon = parsed.result.lon;
        const wrote = await rpc('set_field', { entity: 'project', eid, field: 'lat', value: lat });
        if (!wrote.ok) { showSheetError('Type an address or two numbers.'); return; }
        await rpc('set_field', { entity: 'project', eid, field: 'lon', value: lon });
        await rpc('set_field', { entity: 'project', eid, field: 'location_text', value: text });
        sheet = null;
        notice = null;
        showToast('Found it on the map.', async () => {
          await rpc('set_field', { entity: 'project', eid, field: 'lat', value: prevLat });
          await rpc('set_field', { entity: 'project', eid, field: 'lon', value: prevLon });
          await rpc('set_field', { entity: 'project', eid, field: 'location_text', value: prevText });
          await refresh();
        });
        await refresh();
        return;
      }
      const wrote = await rpc('set_field', { entity: 'project', eid, field: 'location_text', value: text });
      if (!wrote.ok) { showSheetError('Type an address or two numbers.'); return; }
      await rpc('set_field', { entity: 'project', eid, field: 'lat', value: null });
      await rpc('set_field', { entity: 'project', eid, field: 'lon', value: null });
      sheet = null;
      await refresh();
      const hit = await geocodeAddress(text);
      if (hit) {
        await rpc('set_field', { entity: 'project', eid, field: 'lat', value: hit.lat });
        await rpc('set_field', { entity: 'project', eid, field: 'lon', value: hit.lon });
        notice = null;
        showToast('Found it on the map.', async () => {
          await rpc('set_field', { entity: 'project', eid, field: 'lat', value: prevLat });
          await rpc('set_field', { entity: 'project', eid, field: 'lon', value: prevLon });
          await rpc('set_field', { entity: 'project', eid, field: 'location_text', value: prevText });
          await refresh();
        });
        await refresh();
      } else {
        notice = "Saved the address. Couldn't place it on the map yet.";
        render();
      }
      return;
    }
    if (sheet === 'bond') {
      const prev = p && p.bond ? Object.assign({}, p.bond) : {};
      const next = {
        bond_holder: val('bond_holder'),
        bond_type: val('bond_type'),
        bond_amount: val('bond_amount'),
        bond_posted: val('bond_posted'),
      };
      for (const key of Object.keys(next)) {
        await rpc('set_field', { entity: 'project', eid, field: key, value: next[key] });
      }
      sheet = null;
      showToast('Saved', async () => {
        await rpc('set_field', { entity: 'project', eid, field: 'bond_holder', value: prev.holder || '' });
        await rpc('set_field', { entity: 'project', eid, field: 'bond_type', value: prev.type || '' });
        await rpc('set_field', { entity: 'project', eid, field: 'bond_amount', value: prev.amount || '' });
        await rpc('set_field', { entity: 'project', eid, field: 'bond_posted', value: prev.posted || '' });
        await refresh();
      });
      await refresh();
      return;
    }
    if (sheet === 'person') {
      const role = val('role');
      const name = val('name');
      if (!role && !name) { showSheetError('Type a role or a name.'); return; }
      const made = await rpc('create', { entity: 'person', fields: { project_id: eid, role, name } });
      sheet = null;
      showToast('Saved', async () => {
        if (made.ok) await rpc('set_field', { entity: 'person', eid: made.result.eid, field: '_deleted', value: true });
        await refresh();
      });
      await refresh();
      return;
    }
    if (sheet === 'approval') {
      const title = val('title');
      if (!title) { showSheetError('Type the approval name.'); return; }
      const issuer = val('issuer');
      const needed = val('needed_by');
      const made = await rpc('create', { entity: 'approval', fields: { project_id: eid, title, issuer, status: 'Waiting', needed_by: needed } });
      const due = parseDay(needed);
      let todo = null;
      if (due) todo = await rpc('create', { entity: 'todo', fields: { project_id: eid, title, due_ms: due } });
      sheet = null;
      showToast('Saved', async () => {
        if (made.ok) await rpc('set_field', { entity: 'approval', eid: made.result.eid, field: '_deleted', value: true });
        if (todo && todo.ok) await rpc('set_field', { entity: 'todo', eid: todo.result.eid, field: '_deleted', value: true });
        await refresh();
      });
      await refresh();
    }
    if (sheet === 'pair-label') {
      await savePairLabel();
      return;
    }
    if (sheet === 'pair-photo') {
      await savePairPhoto();
    }
  }

  async function photoForPick(side, added) {
    const pick = pickOf(side);
    if (!pick) return '';
    if (pick.kind === 'eid') return pick.eid;
    if (pick.kind !== 'pending') return '';
    const saved = await rpc('save_pending_photo', { project_eid: pid, tz_offset_min: tzOff() });
    if (!saved.ok || !saved.result) return false;
    pendingPhoto = null;
    added.push(saved.result.eid);
    return saved.result.eid;
  }

  async function commitPending(side) {
    const pick = pickOf(side);
    if (!pick || pick.kind !== 'pending') return true;
    const saved = await rpc('save_pending_photo', { project_eid: pid, tz_offset_min: tzOff() });
    if (!saved.ok || !saved.result) return false;
    pendingPhoto = null;
    setPick(side, { kind: 'eid', eid: saved.result.eid });
    rebuildSheet = true;
    await refresh();
    return true;
  }

  async function pickPhoto(side) {
    rememberLabel();
    if (side === 'before' || side === 'after') {
      const other = side === 'after' ? 'before' : 'after';
      const parked = await commitPending(other);
      if (!parked) { showSheetError('Could not keep the other photo.'); return; }
    }
    const res = await rpc('pick_photo', {});
    if (!(res.ok && res.result && res.result.picked)) return;
    if (side === 'before' || side === 'after') setPick(side, { kind: 'pending' });
    rememberPhoto(res.result);
  }

  async function savePairLabel() {
    const text = val('label');
    if (text.length > 200) { showSheetError('Use a shorter label.'); return; }
    if (pairMode !== 'edit') {
      const made = await rpc('create', {
        entity: 'pair',
        fields: { project_id: pid, label: text, created_ms: Date.now() },
      });
      if (!made.ok) { showSheetError('Could not add the pair.'); return; }
      const eid = made.result.eid;
      const added = [];
      const beforeId = await photoForPick('before', added);
      const afterId = await photoForPick('after', added);
      if (beforeId === false || afterId === false) {
        await rpc('set_field', { entity: 'pair', eid, field: '_deleted', value: true });
        showSheetError('Could not add the photo.');
        return;
      }
      if (beforeId) await rpc('set_field', { entity: 'pair', eid, field: 'before_eid', value: beforeId });
      if (afterId) await rpc('set_field', { entity: 'pair', eid, field: 'after_eid', value: afterId });
      clearPairPicks();
      pendingPhoto = null;
      sheet = null;
      showToast('Pair added', async () => {
        await rpc('set_field', { entity: 'pair', eid, field: '_deleted', value: true });
        for (let i = 0; i < added.length; i++) {
          await rpc('set_field', { entity: 'photo', eid: added[i], field: '_deleted', value: true });
        }
        await refresh();
      });
      await refresh();
      return;
    }
    const existing = findPair(pairEid);
    const prev = existing && existing.label ? existing.label : '';
    const eid = await materializePair(pairEid);
    if (!eid) { showSheetError('Could not save the label.'); return; }
    const wrote = await rpc('set_field', { entity: 'pair', eid, field: 'label', value: text });
    if (!wrote.ok) { showSheetError('Use a shorter label.'); return; }
    sheet = null;
    showToast('Label saved', async () => {
      await rpc('set_field', { entity: 'pair', eid, field: 'label', value: prev });
      await refresh();
    });
    await refresh();
  }

  async function savePairPhoto() {
    const side = pairSide === 'after' ? 'after' : 'before';
    const pick = pickOf(side);
    if (!pick) { showSheetError('Choose a photo.'); return; }
    const field = side === 'after' ? 'after_eid' : 'before_eid';
    const existing = findPair(pairEid);
    const prev = existing && existing[side] && existing[side].eid ? existing[side].eid : '';
    const eid = pairEid || await materializePair(pairEid);
    if (!eid) { showSheetError('Choose a photo.'); return; }
    let photoEid = '';
    let uploaded = '';
    if (pick.kind === 'eid') {
      photoEid = pick.eid;
    } else {
      const saved = await rpc('save_pending_photo', { project_eid: pid, tz_offset_min: tzOff() });
      if (!saved.ok || !saved.result) { showSheetError('Choose a photo.'); return; }
      pendingPhoto = null;
      photoEid = saved.result.eid;
      uploaded = photoEid;
    }
    const wrote = await rpc('set_field', { entity: 'pair', eid, field, value: photoEid });
    if (!wrote.ok) { showSheetError('Choose a photo.'); return; }
    clearPairPicks();
    sheet = null;
    showToast('Photo saved', async () => {
      await rpc('set_field', { entity: 'pair', eid, field, value: prev || null });
      if (uploaded) await rpc('set_field', { entity: 'photo', eid: uploaded, field: '_deleted', value: true });
      await refresh();
    });
    await refresh();
  }

  async function confirmRemovePair() {
    const eid = await materializePair(pairEid);
    if (!eid) { sheet = null; render(); return; }
    const saved = await rpc('set_field', { entity: 'pair', eid, field: '_deleted', value: true });
    if (!saved.ok) { showSheetError('Could not remove the pair.'); return; }
    sheet = null;
    showToast('Pair removed', async () => {
      await rpc('set_field', { entity: 'pair', eid, field: '_deleted', value: false });
      await refresh();
    });
    await refresh();
  }

  let sheetPhoto = '';

  async function markDone() {
    const p = findProject();
    if (!p || !p.next_todo) {
      showToast('Nothing to mark done yet', null);
      return;
    }
    const todo = p.next_todo;
    await rpc('set_field', { entity: 'todo', eid: todo, field: 'done', value: true });
    await rpc('set_field', { entity: 'todo', eid: todo, field: 'done_ms', value: Date.now() });
    showToast('Marked done', async () => {
      await rpc('set_field', { entity: 'todo', eid: todo, field: 'done', value: false });
      await rpc('set_field', { entity: 'todo', eid: todo, field: 'done_ms', value: null });
      await refresh();
    });
    await refresh();
  }

  async function addPhoto() {
    const picked = await rpc('pick_photo', {});
    if (!picked.ok || !picked.result || !picked.result.picked) return;
    if (!pid) {
      rememberPhoto(picked.result);
      return;
    }
    const saved = await rpc('save_pending_photo', { project_eid: pid, tz_offset_min: tzOff() });
    if (!saved.ok) { loadState = 'error'; render(); return; }
    showToast('Photo added', async () => {
      await rpc('set_field', { entity: 'photo', eid: saved.result.eid, field: '_deleted', value: true });
      await refresh();
    });
    await refresh();
  }

  async function geocodeAddress(text) {
    if (typeof navigator !== 'undefined' && navigator.onLine === false) return null;
    const url = 'https://geocoding.geo.census.gov/geocoder/locations/onelineaddress?address='
      + encodeURIComponent(text) + '&benchmark=Public_AR_Current&format=json';
    try {
      const res = await fetch(url);
      if (!res.ok) return null;
      const data = await res.json();
      const match = data && data.result && data.result.addressMatches && data.result.addressMatches[0];
      if (!match || !match.coordinates) return null;
      const lat = Number(match.coordinates.y);
      const lon = Number(match.coordinates.x);
      if (!Number.isFinite(lat) || !Number.isFinite(lon)) return null;
      if (lat < -90 || lat > 90 || lon < -180 || lon > 180) return null;
      return { lat, lon };
    } catch (err) {
      return null;
    }
  }

  async function directions() {
    const p = findProject();
    if (p && typeof p.lat === 'number') {
      await rpc('open_directions', { lat: p.lat, lon: p.lon });
      return;
    }
    if (p && p.location_text) {
      await rpc('open_directions', { address: p.location_text });
      return;
    }
    sheet = 'location';
    focusSheet = true;
    sheetError = '';
    render();
  }

  function openPrompt(kind) {
    sheet = kind;
    sheetError = '';
    focusSheet = true;
    render();
  }

  function askPhase(index) {
    const p = findProject();
    if (!p || !Number.isInteger(index) || index < 0 || index >= PHASES.length || index === p.phase) return;
    moveTo = index;
    sheet = 'move';
    sheetError = '';
    focusSheet = true;
    render();
  }

  async function confirmPhase() {
    const p = findProject();
    if (!p || moveTo === p.phase) { sheet = null; render(); return; }
    const dest = PHASES[moveTo];
    const previous = p.phase_name || PHASES[p.phase] || 'Planning';
    const eid = p.eid;
    const saved = await rpc('set_field', { entity: 'project', eid, field: 'phase', value: dest });
    if (!saved.ok) { loadState = 'error'; render(); return; }
    sheet = null;
    showToast('Moved to ' + dest, async () => {
      const undone = await rpc('set_field', { entity: 'project', eid, field: 'phase', value: previous });
      if (!undone || !undone.ok) {
        showToast("Couldn't undo. The project is still in " + dest, null);
        return;
      }
      await refresh();
    });
    await refresh();
  }

  document.addEventListener('click', (e) => {
    const fig = e.target.closest('figure[data-href]');
    if (fig && !e.target.closest('[data-act]')) {
      location.hash = fig.dataset.href;
      return;
    }
    const map = e.target.closest('.map');
    if (map && !e.target.closest('[data-act]')) {
      openPrompt('location');
      return;
    }
    const el = e.target.closest('[data-act]');
    if (!el) return;
    const act = el.dataset.act;
    if (act === 'close-sheet-bg' && e.target !== el) return;
    if (['fold', 'unfold', 'menu', 'retry', 'undo', 'create', 'close-sheet', 'close-sheet-bg', 'pick', 'save', 'mark-done', 'add-photo', 'prompt', 'caption', 'directions', 'phase', 'confirm-phase', 'add-pair', 'edit-pair', 'pair-photo', 'remove-pair', 'confirm-remove-pair', 'choose-photo', 'view-pair', 'preview-photo'].includes(act)) {
      e.preventDefault();
    }
    if (act === 'fold') {
      folded = !folded;
      try { localStorage.setItem('reclamation.fold', folded ? '1' : '0'); } catch (err) {}
      render();
    }
    if (act === 'unfold') {
      folded = false;
      try { localStorage.setItem('reclamation.fold', '0'); } catch (err) {}
      searchFocused = true;
      render();
    }
    if (act === 'menu') { menuOpen = !menuOpen; render(); }
    if (act === 'retry') { loadState = 'loading'; render(); refresh(); }
    if (act === 'undo') {
      const undo = toastUndo;
      toast = null;
      toastUndo = null;
      clearTimeout(toastTimer);
      render();
      if (undo) undo();
    }
    if (act === 'close-sheet' || act === 'close-sheet-bg') {
      if (pendingPhoto) rpc('clear_photo', {});
      sheet = null;
      sheetError = '';
      pendingPhoto = null;
      clearPairPicks();
      if ((location.hash || '') === '#new') history.replaceState(null, '', '#home');
      render();
    }
    if (act === 'clear-photo') {
      pendingPhoto = null;
      rpc('clear_photo', {});
      const slot = document.querySelector('.sheet [data-photo-slot]');
      if (slot) slot.outerHTML = photoSlot();
      else render();
    }
    if (act === 'pick') pickPhoto(el.dataset.side || '');
    if (act === 'choose-photo') {
      rememberLabel();
      const side = el.dataset.side === 'after' ? 'after' : 'before';
      const current = pickOf(side);
      if (current && current.kind === 'pending') {
        pendingPhoto = null;
        rpc('clear_photo', {});
      }
      setPick(side, { kind: 'eid', eid: el.dataset.photo || '' });
      rebuildSheet = true;
      render();
    }
    if (act === 'create') createProject();
    if (act === 'save') saveSheet();
    if (act === 'phase') askPhase(Number(el.dataset.phase));
    if (act === 'confirm-phase') confirmPhase();
    if (act === 'add-pair') {
      pairMode = 'add';
      pairEid = '';
      pairSide = 'before';
      clearPairPicks();
      if (pendingPhoto) rpc('clear_photo', {});
      pendingPhoto = null;
      openPrompt('pair-label');
    }
    if (act === 'edit-pair') {
      pairMode = 'edit';
      pairEid = el.dataset.pair || '';
      openPrompt('pair-label');
    }
    if (act === 'pair-photo') {
      pairEid = el.dataset.pair || pairEid || '';
      pairSide = el.dataset.side === 'after' ? 'after' : 'before';
      clearPairPicks();
      if (pendingPhoto) rpc('clear_photo', {});
      pendingPhoto = null;
      const current = findPair(pairEid);
      const have = current && current[pairSide] && current[pairSide].eid;
      if (have) setPick(pairSide, { kind: 'eid', eid: have });
      openPrompt('pair-photo');
    }
    if (act === 'view-pair') {
      pairEid = el.dataset.pair || '';
      openPrompt('pair-view');
    }
    if (act === 'preview-photo') {
      previewEid = el.dataset.photo || '';
      openPrompt('photo-preview');
    }
    if (act === 'remove-pair') {
      pairEid = el.dataset.pair || '';
      openPrompt('remove-pair');
    }
    if (act === 'confirm-remove-pair') confirmRemovePair();
    if (act === 'mark-done') markDone();
    if (act === 'add-photo') addPhoto();
    if (act === 'directions') directions();
    if (act === 'prompt') openPrompt(el.dataset.prompt);
    if (act === 'caption') {
      sheetPhoto = el.dataset.photo || '';
      openPrompt('caption');
    }
  });

  document.addEventListener('input', (e) => {
    if (e.target.matches && e.target.matches('.search input')) {
      search = e.target.value;
      searchFocused = true;
      render();
    }
    if (e.target.dataset && e.target.dataset.act === 'ba') {
      const pair = e.target.closest('.pair');
      const box = pair ? pair.querySelector('.ba') : document.querySelector('.ba');
      if (box) box.style.setProperty('--cut', e.target.value + '%');
    }
  });

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && sheet && e.target.closest && e.target.closest('.sheet')) {
      const tag = e.target.tagName;
      if (tag === 'TEXTAREA') return;
      if (tag === 'INPUT') {
        const type = (e.target.getAttribute('type') || 'text').toLowerCase();
        const skip = { button: 1, submit: 1, checkbox: 1, radio: 1, file: 1, range: 1, color: 1 };
        if (!skip[type]) {
          const main = document.querySelector('.sheet .btn.main');
          if (main) {
            e.preventDefault();
            main.click();
          }
        }
      }
    }
    if (e.key === 'Enter' && e.target.classList && e.target.classList.contains('map')) {
      openPrompt('location');
    }
    const step = (e.key === 'Enter' || e.key === ' ') && e.target.closest && e.target.closest('[data-act="phase"]');
    if (step) {
      e.preventDefault();
      step.click();
    }
    if (e.key === 'Escape' && sheet) {
      if (pendingPhoto) rpc('clear_photo', {});
      pendingPhoto = null;
      clearPairPicks();
      sheet = null;
      sheetError = '';
      render();
    }
  });

  window.addEventListener('hashchange', () => {
    parseHash();
    menuOpen = false;
    render();
    window.scrollTo(0, 0);
  });

  function paintMapIfNeeded() {
    const map = document.querySelector('.map[data-lat]');
    if (!map) return;
    const lat = Number(map.dataset.lat);
    const lon = Number(map.dataset.lon);
    if (!Number.isFinite(lat) || !Number.isFinite(lon)) return;
    drawTiles(map, lat, lon);
  }

  function worldPx(lat, lon, zoom) {
    const latC = Math.max(-85.05112878, Math.min(85.05112878, lat));
    const n = 2 ** zoom;
    const x = (lon + 180) / 360 * n * 256;
    const latRad = latC * Math.PI / 180;
    const y = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * n * 256;
    return { x, y };
  }

  async function drawTiles(map, lat, lon) {
    const zoom = 13;
    const w = map.clientWidth || 400;
    const h = map.clientHeight || 200;
    const token = String(lat) + ',' + String(lon) + ':' + w + 'x' + h;
    map.dataset.paint = token;
    const center = worldPx(lat, lon, zoom);
    const originX = center.x - w / 2;
    const originY = center.y - h / 2;
    const x0 = Math.floor(originX / 256);
    const y0 = Math.floor(originY / 256);
    const x1 = Math.floor((originX + w) / 256);
    const y1 = Math.floor((originY + h) / 256);
    const canvas = document.createElement('canvas');
    const scale = window.devicePixelRatio || 1;
    canvas.width = Math.round(w * scale);
    canvas.height = Math.round(h * scale);
    canvas.style.width = '100%';
    canvas.style.height = '100%';
    const ctx = canvas.getContext('2d');
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.fillStyle = '#F7F7F5';
    ctx.fillRect(0, 0, w, h);
    let any = false;
    let offline = false;
    let missing = false;
    for (let tx = x0; tx <= x1; tx++) {
      for (let ty = y0; ty <= y1; ty++) {
        if (tx < 0 || ty < 0) continue;
        const res = await rpc('tile', { z: zoom, x: tx, y: ty });
        if (map.dataset.paint !== token) return;
        const result = res && res.ok ? res.result : null;
        const b64 = result && result.b64;
        if (!b64) {
          if (result && result.reason === 'offline') offline = true;
          else missing = true;
          continue;
        }
        try {
          const img = await loadImage('data:' + (result.mime || 'image/jpeg') + ';base64,' + b64);
          if (map.dataset.paint !== token) return;
          ctx.drawImage(img, tx * 256 - originX, ty * 256 - originY, 256, 256);
          any = true;
        } catch (e) {
          missing = true;
        }
      }
    }
    if (map.dataset.paint !== token) return;
    if (!any) {
      const text = offline
        ? "You're offline, and the map for this place isn't saved on this computer yet."
        : "This map picture isn't available.";
      showMapNote(map, text);
      hideTapHint(map);
      return;
    }
    drawPin(ctx, w / 2, h / 2);
    map.textContent = '';
    map.appendChild(canvas);
    showTapHint(map);
    const cap = map.parentElement && map.parentElement.querySelector('.map-cap');
    if (cap && !cap.querySelector('.map-source')) {
      const line = document.createElement('span');
      line.className = 'sec map-source';
      line.textContent = 'Map: U.S. Geological Survey';
      cap.appendChild(line);
    }
    if (offline || missing) {
      const text = offline
        ? "You're offline. Part of this map isn't saved on this computer yet."
        : "Part of this map isn't available.";
      if (cap && !cap.querySelector('.map-gap')) {
        const line = document.createElement('span');
        line.className = 'sec map-gap';
        line.textContent = text;
        cap.appendChild(line);
      }
    }
  }

  function showMapNote(map, text) {
    map.textContent = '';
    map.setAttribute('aria-label', text);
    const note = document.createElement('p');
    note.className = 'sec map-note';
    note.textContent = text;
    map.appendChild(note);
  }

  function tapHint(map) {
    return map.parentElement && map.parentElement.querySelector('[data-tap]');
  }

  function hideTapHint(map) {
    const hint = tapHint(map);
    if (hint) hint.hidden = true;
  }

  function showTapHint(map) {
    const hint = tapHint(map);
    if (hint) hint.hidden = false;
  }

  function drawPin(ctx, x, y) {
    ctx.fillStyle = '#8E2A17';
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.bezierCurveTo(x - 14, y - 20, x - 18, y - 28, x - 18, y - 36);
    ctx.arc(x, y - 36, 18, Math.PI, 0, false);
    ctx.bezierCurveTo(x + 18, y - 28, x + 14, y - 20, x, y);
    ctx.fill();
    ctx.fillStyle = '#F7F7F5';
    ctx.beginPath();
    ctx.arc(x, y - 36, 6, 0, Math.PI * 2);
    ctx.fill();
  }

  function loadImage(src) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => resolve(img);
      img.onerror = reject;
      img.src = src;
    });
  }

  parseHash();
  const fixture = window.__reclamationFixture;
  if (fixture && fixture.screen) model = fixture.screen;
  if (fixture && fixture.toast) toast = fixture.toast;
  if (fixture && fixture.state === 'loading') {
    loadState = 'loading';
    render();
  } else if (fixture && fixture.state === 'error') {
    loadState = 'error';
    render();
  } else if (fixture) {
    loadState = 'ready';
    render();
  } else {
    render();
    refresh();
  }
})();
