/* Reclamation. Face v1 markup, wired to the change log. No sample projects. */
(function () {
  const PHASES = ['Planning', 'Getting approvals', 'Building', 'Running', 'Early cleanup', 'Closing earthwork', 'Final reseeding', 'Watching regrowth', 'Bond release'];
  const ST = { late: ['Overdue', 'alert'], soon: ['Due soon', 'clock'], ok: ['On track', 'check'], info: ['This week', 'cal'], done: ['Done', 'check'] };
  const I = {
    home: '<path d="M3 11 12 4l9 7"/><path d="M5 10v10h14V10"/>',
    cal: '<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>',
    photo: '<rect x="3" y="5" width="18" height="14" rx="2"/><circle cx="9" cy="10" r="2"/><path d="m21 17-5-5-9 7"/>',
    gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9 7 7M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1"/>',
    person: '<circle cx="12" cy="8" r="3.2"/><path d="M5 19c1.2-3.2 3.4-4.8 7-4.8s5.8 1.6 7 4.8"/>',
    equip: '<path d="M4 15V9h3l2-3h6l2 3h3v6"/><circle cx="8" cy="16.5" r="1.7"/><circle cx="16" cy="16.5" r="1.7"/>',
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
  let peopleFilter = 'All';
  let equipFilter = 'All';
  let opsPerson = '';
  let opsEquip = '';
  let calCursor = null;
  let calMode = 'month';
  let calProject = '';
  let calPerson = '';
  let calEquip = '';
  let formDraft = null;
  let shopOn = false;
  const CAL_MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  const CAL_DOW = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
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
      return Promise.resolve({ ok: true, result: { picked: true, name: 'meadow.jpg', located: true, src: 'photos/meadow.jpg' } });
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
    const nav = [['home', 'Home', 'home'], ['calendar', 'Calendar', 'cal'], ['coming', 'Coming up', 'cal'], ['people', 'People', 'person'], ['equipment', 'Equipment', 'equip'], ['photos', 'Photos', 'photo'], ['settings', 'Settings', 'gear']];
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
    const trail = crumb === 'path'
      ? `<a class="btn quiet crumb" href="#home"><span>Home</span></a><span class="sep sec" aria-hidden="true">&gt;</span>`
      : crumb
        ? `<a class="btn quiet crumb" href="#home">${ic('back')}<span>Home</span></a><span class="sep sec" aria-hidden="true">›</span>`
        : '';
    return `<header class="top"><button class="btn quiet iconbtn menubtn" data-act="menu" aria-label="Open menu">${ic('menu')}</button>
  <div class="crumbs">${trail}<h1>${esc(title)}</h1></div>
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
    if (Array.isArray(p.pairs)) return p.pairs;
    if (p.before && p.after) return [{ eid: '', label: '', legacy: true, before: p.before, after: p.after }];
    return [];
  }

  function pairWhen(side, word) {
    if (!side) return esc(word);
    return `${esc(word)} · ${esc(side.when || 'Photo date')}`;
  }

  function pairLayer(side, which) {
    if (side && photoSha(side)) return sceneOf(side);
    const name = which === 'After' ? 'after' : 'before';
    return `<span class="sec pair-missing">Add the ${name} photo</span>`;
  }

  function pairBlock(pair, index) {
    const eid = pair.eid || '';
    const id = 'ba-' + (eid || ('legacy-' + index));
    const heading = pair.label ? `<h3 class="grp-h">${esc(pair.label)}</h3>` : '';
    const beforeBtn = pair.before ? 'Change before photo' : 'Choose before photo';
    const afterBtn = pair.after ? 'Change after photo' : 'Choose after photo';
    return `<div class="pair" data-pair="${esc(eid)}">
  ${heading}<div class="ba" style="--cut:50%"><div class="layer photo">${pairLayer(pair.before, 'Before')}</div><div class="layer photo after">${pairLayer(pair.after, 'After')}</div><div class="handle"></div></div>
  <div class="ba-labels strip"><b>${pairWhen(pair.before, 'Before')}</b><b>${pairWhen(pair.after, 'After')}</b></div>
  <label class="visually-hidden" for="${esc(id)}">Drag to compare before and after</label><input id="${esc(id)}" type="range" min="0" max="100" value="50" data-act="ba">
  <div class="pair-actions"><button class="btn" data-act="edit-pair" data-pair="${esc(eid)}">${ic('note')}<span>Edit label</span></button><button class="btn" data-act="pair-photo" data-pair="${esc(eid)}" data-side="before">${ic('photo')}<span>${beforeBtn}</span></button><button class="btn" data-act="pair-photo" data-pair="${esc(eid)}" data-side="after">${ic('photo')}<span>${afterBtn}</span></button><button class="btn quiet" data-act="remove-pair" data-pair="${esc(eid)}">${ic('x')}<span>Remove</span></button></div></div>`;
  }

  function timeline(p) {
    const groups = p.groups || [];
    const groupHtml = groups.map((g) => `<h3 class="grp-h">${esc(g.phase_name)} <span class="sec">· ${esc(g.label)}</span></h3><div class="thumbs">${(g.photos || []).map((ph) => `<figure>${photoMarkup(ph)}<figcaption class="strip"><b>${esc(ph.when || 'Photo date')}</b><button class="btn quiet cap" data-act="caption" data-photo="${esc(ph.eid || '')}">${ic('note')}<span>${ph.caption ? esc(ph.caption) : 'Add caption'}</span></button></figcaption></figure>`).join('')}</div>`).join('');
    const pairs = pairList(p).map((pair, index) => pairBlock(pair, index)).join('');
    const compare = `<div class="card-h"><h3 class="grp-h">Before and after</h3><button class="btn" data-act="add-pair">${ic('plus')}<span>Add a pair</span></button></div>
  ${pairs}`;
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
    const approvals = (p.approvals || []).map((a) => `<div class="det-row"><b>${esc(a.title)}</b>${a.issuer ? `<span class="sec">${esc(a.issuer)}</span>` : ''}${status(a.kind || 'info', a.status || 'Waiting')}${a.needed_by ? `<span class="sec">${esc(a.needed_by)}</span>` : ''}</div>`).join('');
    const bond = p.bond || {};
    const bondBits = [];
    if (bond.holder) bondBits.push(`<b>${esc(bond.holder)}</b>`);
    if (bond.type) bondBits.push(`<span class="sec">${esc(bond.type)}</span>`);
    if (p.bond_word) bondBits.push(status(p.bond_kind || 'info', p.bond_word));
    if (bond.amount) bondBits.push(`<b>${esc(bond.amount)}</b>`);
    if (bond.posted) bondBits.push(`<span class="sec">${esc(bond.posted)}</span>`);
    const bondRow = bondBits.length ? `<div class="det-row">${bondBits.join('')}</div>` : '';
    const people = scheduleSection(p);
    const notes = (p.notes || []).map((n) => `<div class="det-row"><b>${esc(n.title || 'Note')}</b><span class="sec">${esc(n.when || n.body || '')}</span></div>`).join('');
    const blocks = [
      ['Approvals', approvals, 'Add the permit date', 'approval'],
      ['Cleanup bond', bondRow, 'Add the bond details', 'bond'],
      ['People and equipment', people, '', 'schedule'],
      ['Notes', notes, 'Add a note', 'note'],
    ];
    return `<section class="card det"><h2>Details</h2>${blocks.map((b, i) => {
      const prompt = b[3] === 'schedule' ? '' : `<button class="btn prompt" data-act="prompt" data-prompt="${b[3]}">${ic('plus')}<span>${b[2]}</span></button>`;
      const open = i === 0 || b[0] === 'People and equipment';
      return `<details ${open ? 'open' : ''}><summary class="btn quiet sum"><b>${b[0]}</b>${ic('chev', 'chev')}</summary>
  <div class="det-body">${b[1]}${prompt}</div></details>`;
    }).join('')}</section>`;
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
    const slot = document.querySelector('.sheet [data-photo-slot]');
    if (slot && (sheet === 'new' || sheet === 'pair-photo')) slot.outerHTML = photoSlot();
    else render();
  }

  function field(label, name, placeholder, type) {
    return `<label class="field"><b>${label}</b><input type="${type || 'text'}" data-field="${name}" placeholder="${esc(placeholder || '')}"></label>`;
  }

  function isoParts(y, m, d) {
    return String(y).padStart(4, '0') + '-' + String(m).padStart(2, '0') + '-' + String(d).padStart(2, '0');
  }

  function todayIso() {
    if (model && /^\d{4}-\d{2}-\d{2}$/.test(model.today || '')) return model.today;
    const d = new Date();
    return isoParts(d.getFullYear(), d.getMonth() + 1, d.getDate());
  }

  function usDate(iso) {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso || '');
    return m ? m[2] + '/' + m[3] + '/' + m[1] : (iso || '');
  }

  function rangesOverlap(a0, a1, b0, b1) {
    return !!(a0 && a1 && b0 && b1 && a0 <= b1 && b0 <= a1);
  }

  function activeBookings() {
    return (model.bookings || []).filter((b) => !b.removed);
  }

  function roster(kind) {
    return (model[kind] || []).filter((row) => !row.archived);
  }

  function opsStatus(word) {
    const map = {
      'On site': ['info', 'pin'],
      Booked: ['soon', 'clock'],
      Available: ['ok', 'check'],
      'In shop': ['warn', 'alert'],
      Overlap: ['late', 'alert'],
      Scheduled: ['ok', 'check'],
    };
    const pair = map[word] || ['info', 'info'];
    return `<span class="status ${pair[0]}">${ic(pair[1])}<span>${esc(word)}</span></span>`;
  }

  function countStatus(rows, label) {
    if (label === 'All') return rows.length;
    return rows.filter((row) => row.status === label).length;
  }

  function filterChips(kind, labels, current) {
    const rows = roster(kind);
    const act = kind === 'people' ? 'people-filter' : 'equip-filter';
    return labels.map((label) => {
      const on = current === label;
      return `<button type="button" class="ops-chip${on ? ' is-on' : ''}" data-act="${act}" data-status="${esc(label)}" aria-pressed="${on ? 'true' : 'false'}">${esc(label)} <span class="sec">${countStatus(rows, label)}</span></button>`;
    }).join('');
  }

  function hoverAttr(payload) {
    return esc(JSON.stringify(payload));
  }

  function hoverBit(label, value) {
    return `<span class="ops-hover-bit"><b>${esc(label)}</b> ${esc(value || '—')}</span>`;
  }

  function hoverHtml(payload) {
    if (!payload) return '';
    if (payload.kind === 'person') {
      return hoverBit('Person', payload.name) + hoverBit('Current project', payload.project) + hoverBit('Location', payload.location) + hoverBit('Next open', payload.next);
    }
    if (payload.kind === 'equipment') {
      return hoverBit('Machine', payload.name) + hoverBit('Where now', payload.where) + hoverBit('Operator', payload.operator) + hoverBit('Free next', payload.next);
    }
    const flag = payload.conflict ? opsStatus('Overlap') : '';
    return hoverBit('Project', payload.project) + hoverBit('Location', payload.location) + hoverBit('Person', payload.person) + hoverBit('Equipment', payload.equipment) + hoverBit('Dates', payload.dates) + flag;
  }

  function unitPill(id) {
    if (!id) return '';
    const label = /^unit/i.test(String(id)) ? String(id) : 'Unit #' + id;
    return `<span class="ops-unit">${esc(label)}</span>`;
  }

  function bookingHover(b) {
    const machine = b.equipment_name ? (b.unit_id ? b.equipment_name + ' ' + unitText(b.unit_id) : b.equipment_name) : 'Unassigned';
    return {
      kind: 'booking',
      project: b.project_name || 'Project',
      location: b.site_location || '—',
      person: b.person_name || 'Unassigned',
      equipment: machine,
      dates: usDate(b.start_date) + ' – ' + usDate(b.end_date),
      conflict: !!b.overlap,
    };
  }

  function unitText(id) {
    if (!id) return '';
    return /^unit/i.test(String(id)) ? String(id) : 'Unit #' + id;
  }

  function bookingRows(list, empty) {
    if (!list || !list.length) return `<p class="sec">${esc(empty)}</p>`;
    return list.map((b) => {
      const who = [b.person_name, b.equipment_name].filter(Boolean).join(' · ');
      return `<button type="button" class="ops-book-row${b.overlap ? ' is-conflict' : ''}" data-act="edit-booking" data-id="${esc(b.id)}" data-hover="${hoverAttr(bookingHover(b))}"><b>${esc(b.project_name || 'Project')}</b><span class="sec">${esc(b.site_location || '')}</span><span class="sec">${esc(usDate(b.start_date))} – ${esc(usDate(b.end_date))}</span>${who ? `<span class="sec">${esc(who)}</span>` : ''}${b.overlap ? opsStatus('Overlap') : ''}</button>`;
    }).join('');
  }

  function scheduleSection(p) {
    if (!p.schedule) {
      return (p.people || []).map((n) => `<div class="det-row"><b>${esc(n.role)}</b><span class="sec">${esc(n.name)}</span></div>`).join('');
    }
    const books = p.schedule;
    const block = (title, rows) => `<h3 class="grp-h">${esc(title)}</h3>${bookingRows(rows, 'None yet.')}`;
    const activity = (p.activity || []).map((item) => `<div class="det-row"><b>Schedule</b><span class="sec">${esc(item.text || '')}</span><span class="sec">${esc(item.when || '')}</span></div>`).join('');
    return `<div class="sched">${block('Current', books.current)}${block('Upcoming', books.upcoming)}${block('Past', books.past)}${activity}<button class="btn prompt" type="button" data-act="book-project">${ic('plus')}<span>Assign / Book</span></button></div>`;
  }

  function opsGate(title) {
    if (loadState === 'loading') return `${topbar(title, 'path')}<main class="page-main"><div class="loading-line">${ic('load', 'spin')}<b>Loading your projects</b></div></main>`;
    if (loadState === 'error') return `${topbar(title, 'path')}<main class="page-main"><div class="notice" role="alert">${status('late', 'Could not open your projects')}</div><div class="notice-body"><p>Nothing was lost. Your changes are kept on this device.</p><button class="btn main" data-act="retry">${ic('sync')}<span>Try again</span></button></div></main>`;
    return '';
  }

  function personWhere(p) {
    if (p.status === 'On site') return p.where || [p.current_project, p.location].filter(Boolean).join(' · ');
    return p.home_base || p.location || '';
  }

  function filteredPeople() {
    return roster('people').filter((p) => peopleFilter === 'All' || p.status === peopleFilter);
  }

  function filteredEquipment() {
    return roster('equipment').filter((row) => equipFilter === 'All' || row.status === equipFilter);
  }

  function personRow(p, selected) {
    const payload = {
      kind: 'person',
      name: p.name,
      project: p.current_project || '—',
      location: p.location || p.home_base || '—',
      next: p.next_open || 'Available now',
      conflict: false,
    };
    return `<button type="button" class="ops-row${selected ? ' is-selected' : ''}" data-act="select-person" data-id="${esc(p.id)}" data-hover="${hoverAttr(payload)}"><span class="ops-main"><b>${esc(p.name)}</b><span class="sec">${esc([p.role, p.phone].filter(Boolean).join(' · '))}</span><span class="sec">${esc(personWhere(p))}</span></span><span class="ops-meta">${opsStatus(p.status || 'Available')}<span class="sec">Open: ${esc(p.next_open || 'Available now')}</span></span></button>`;
  }

  function equipmentRow(row, selected) {
    const where = row.status === 'On site' ? (row.where_now || [row.current_project, row.location].filter(Boolean).join(' · ')) : (row.where_now || row.home_base || '');
    const payload = {
      kind: 'equipment',
      name: row.unit_id ? row.name + ' · ' + unitText(row.unit_id) : row.name,
      where: where || '—',
      operator: row.current_operator || 'Unassigned',
      next: row.free_next || 'Available now',
      conflict: false,
    };
    return `<button type="button" class="ops-row${selected ? ' is-selected' : ''}" data-act="select-equip" data-id="${esc(row.id)}" data-hover="${hoverAttr(payload)}"><span class="ops-main"><span class="ops-kicker"><b>${esc(row.name)}</b>${unitPill(row.unit_id)}</span><span class="sec">${esc([row.equipment_type, row.current_operator || 'Unassigned'].filter(Boolean).join(' · '))}</span><span class="sec">${esc(where)}</span></span><span class="ops-meta">${opsStatus(row.status || 'Available')}<span class="sec">Free: ${esc(row.free_next || 'Available now')}</span></span></button>`;
  }

  function personDetail(p) {
    if (!p) return '<section class="card ops-detail"><p class="sec">Add a person to see their jobs.</p></section>';
    const books = p.bookings || { current: [], upcoming: [], past: [] };
    const current = (books.current || [])[0];
    const cur = current
      ? `<b>${esc(current.project_name || 'Project')}</b><div class="sec">${esc(current.site_location || p.location || '')}</div><div class="sec">${esc(usDate(current.start_date))} – ${esc(usDate(current.end_date))}</div>`
      : `<span class="sec">${esc(p.home_base || 'No job today')}</span>`;
    return `<section class="card ops-detail"><div class="card-h"><div><h2>${esc(p.name)}</h2><span class="sec">${esc([p.role, p.phone].filter(Boolean).join(' · '))}</span></div><div class="ops-actions"><button type="button" class="btn" data-act="edit-person" data-id="${esc(p.id)}">Edit</button><button type="button" class="btn main" data-act="book-person" data-id="${esc(p.id)}">Assign / Book</button></div></div><div class="ops-box is-current"><h3>Current job &amp; location</h3>${cur}</div><div><h3>Future bookings</h3>${bookingRows(books.upcoming, 'No future bookings.')}</div><div><h3>Past jobs</h3>${bookingRows(books.past, 'No past jobs.')}</div></section>`;
  }

  function equipmentDetail(row) {
    if (!row) return '<section class="card ops-detail"><p class="sec">Add a machine to see its jobs.</p></section>';
    const books = row.bookings || { current: [], upcoming: [], past: [] };
    const current = (books.current || [])[0];
    const cur = `<b>${esc(row.where_now || row.home_base || 'Yard')}</b><div class="sec">Operator: ${esc(row.current_operator || 'Unassigned')}</div>${current ? `<div class="sec">${esc(usDate(current.start_date))} – ${esc(usDate(current.end_date))}</div>` : ''}`;
    return `<section class="card ops-detail"><div class="card-h"><div><h2>${esc(row.name)} ${unitPill(row.unit_id)}</h2><span class="sec">${esc(row.equipment_type || '')}</span></div><div class="ops-actions"><button type="button" class="btn" data-act="edit-equipment" data-id="${esc(row.id)}">Edit</button><button type="button" class="btn main" data-act="book-equip" data-id="${esc(row.id)}">Book equipment</button></div></div><div class="ops-box is-current"><h3>Current job &amp; location</h3>${cur}</div><div><h3>Future bookings</h3>${bookingRows(books.upcoming, 'No future bookings.')}</div><div><h3>Past jobs</h3>${bookingRows(books.past, 'No past jobs.')}</div></section>`;
  }

  function peoplePage() {
    const gate = opsGate('People');
    if (gate) return gate;
    const list = filteredPeople();
    const selected = list.find((p) => p.id === opsPerson) || list[0] || null;
    const actions = `<a class="btn" href="#calendar">Open Calendar</a><button type="button" class="btn main" data-act="add-person">${ic('plus')}<span>Add person</span></button>`;
    const rows = list.length ? list.map((p) => personRow(p, selected && p.id === selected.id)).join('') : '<p class="sec">No people yet.</p>';
    return `${topbar('People', 'path')}<main class="page-main ops-page"><div class="ops-toolbar"><div class="ops-filters">${filterChips('people', ['All', 'On site', 'Booked', 'Available'], peopleFilter)}</div><div class="ops-actions">${actions}</div></div><div class="ops-hover-bar" data-idle="Hover a person to see the current job."><span>Hover a person to see the current job.</span></div><div class="ops-split"><section class="card ops-list-card"><h2>Crew</h2><div class="ops-list">${rows}</div></section>${personDetail(selected)}</div></main>`;
  }

  function equipmentPage() {
    const gate = opsGate('Equipment');
    if (gate) return gate;
    const list = filteredEquipment();
    const selected = list.find((row) => row.id === opsEquip) || list[0] || null;
    const actions = `<a class="btn" href="#calendar">Open Calendar</a><button type="button" class="btn main" data-act="add-equipment">${ic('plus')}<span>Add equipment</span></button>`;
    const rows = list.length ? list.map((row) => equipmentRow(row, selected && row.id === selected.id)).join('') : '<p class="sec">No equipment yet.</p>';
    return `${topbar('Equipment', 'path')}<main class="page-main ops-page"><div class="ops-toolbar"><div class="ops-filters">${filterChips('equipment', ['All', 'On site', 'Available', 'In shop'], equipFilter)}</div><div class="ops-actions">${actions}</div></div><div class="ops-hover-bar" data-idle="Hover a machine to see where it is."><span>Hover a machine to see where it is.</span></div><div class="ops-split"><section class="card ops-list-card"><h2>Fleet</h2><div class="ops-list">${rows}</div></section>${equipmentDetail(selected)}</div></main>`;
  }

  function calendarCursor() {
    if (calCursor) return calCursor;
    const iso = todayIso();
    return { y: Number(iso.slice(0, 4)), m: Number(iso.slice(5, 7)) };
  }

  function shiftMonth(cursor, delta) {
    let m = cursor.m + delta;
    let y = cursor.y;
    while (m < 1) { m += 12; y -= 1; }
    while (m > 12) { m -= 12; y += 1; }
    return { y: y, m: m };
  }

  function monthGrid(cursor) {
    const firstDow = new Date(cursor.y, cursor.m - 1, 1).getDay();
    const count = new Date(cursor.y, cursor.m, 0).getDate();
    const cells = [];
    for (let i = 0; i < firstDow; i += 1) {
      const day = new Date(cursor.y, cursor.m - 1, 1 - (firstDow - i));
      cells.push({ iso: isoParts(day.getFullYear(), day.getMonth() + 1, day.getDate()), day: day.getDate(), inMonth: false });
    }
    for (let d = 1; d <= count; d += 1) cells.push({ iso: isoParts(cursor.y, cursor.m, d), day: d, inMonth: true });
    while (cells.length % 7 !== 0) {
      const last = cells[cells.length - 1].iso.split('-').map(Number);
      const day = new Date(last[0], last[1] - 1, last[2] + 1);
      cells.push({ iso: isoParts(day.getFullYear(), day.getMonth() + 1, day.getDate()), day: day.getDate(), inMonth: false });
    }
    return cells;
  }

  function visibleBookings() {
    return activeBookings().filter((b) => {
      if (calProject && b.project_id !== calProject) return false;
      if (calPerson && b.person_id !== calPerson) return false;
      if (calEquip && b.equipment_id !== calEquip) return false;
      return true;
    }).slice().sort((a, b) => (a.start_date || '').localeCompare(b.start_date || '') || String(a.id).localeCompare(String(b.id)));
  }

  function selectOptions(name, value, options) {
    const opts = options.map((opt) => `<option value="${esc(opt.value)}"${opt.value === value ? ' selected' : ''}>${esc(opt.label)}</option>`).join('');
    return `<select class="ops-select" data-field="${esc(name)}" aria-label="${esc(options[0] ? options[0].label : name)}">${opts}</select>`;
  }

  function calendarPage() {
    const gate = opsGate('Calendar');
    if (gate) return gate;
    const cursor = calendarCursor();
    const jobs = visibleBookings();
    const projects = [{ value: '', label: 'All projects' }].concat((model.projects || []).map((p) => ({ value: p.eid, label: p.name })));
    const people = [{ value: '', label: 'All people' }].concat(roster('people').map((p) => ({ value: p.id, label: p.name })));
    const machines = [{ value: '', label: 'All equipment' }].concat(roster('equipment').map((row) => ({ value: row.id, label: row.name })));
    const filters = `${selectOptions('cal-project', calProject, projects)}${selectOptions('cal-person', calPerson, people)}${selectOptions('cal-equip', calEquip, machines)}<button type="button" class="ops-chip${calMode === 'month' ? ' is-on' : ''}" data-act="cal-mode" data-mode="month" aria-pressed="${calMode === 'month' ? 'true' : 'false'}">Month</button><button type="button" class="ops-chip${calMode === 'list' ? ' is-on' : ''}" data-act="cal-mode" data-mode="list" aria-pressed="${calMode === 'list' ? 'true' : 'false'}">List</button>`;
    const head = `<div class="cal-nav"><button type="button" class="btn" data-act="cal-prev" aria-label="Previous month">&lt;</button><h2>${esc(CAL_MONTHS[cursor.m - 1] || '')} ${cursor.y}</h2><button type="button" class="btn" data-act="cal-next" aria-label="Next month">&gt;</button><button type="button" class="btn main" data-act="new-booking">${ic('plus')}<span>New booking</span></button></div>`;
    let body = '';
    if (calMode === 'list') {
      const rows = jobs.length ? jobs.map((b) => {
        const equip = [b.equipment_name, b.person_name || 'Unassigned'].filter(Boolean).join(' · ');
        return `<button type="button" class="cal-list-row${b.overlap ? ' is-conflict' : ''}" data-act="edit-booking" data-id="${esc(b.id)}" data-hover="${hoverAttr(bookingHover(b))}"><span class="ops-main"><b>${esc(usDate(b.start_date))} – ${esc(usDate(b.end_date))}</b><span>${esc(b.project_name || 'Project')}${b.site_location ? ' · ' + esc(b.site_location) : ''}</span><span class="sec">${esc(equip)}</span></span>${b.overlap ? opsStatus('Overlap') : opsStatus('Scheduled')}</button>`;
      }).join('') : '<p class="sec">No bookings yet.</p>';
      body = `<div class="cal-list">${rows}</div>`;
    } else {
      const cells = monthGrid(cursor);
      const dow = CAL_DOW.map((name) => `<div class="cal-dow">${name}</div>`).join('');
      const days = cells.map((cell) => {
        const chips = jobs.filter((b) => b.start_date <= cell.iso && cell.iso <= b.end_date).map((b) => `<button type="button" class="cal-event${b.overlap ? ' is-conflict' : ''}" data-act="edit-booking" data-id="${esc(b.id)}" data-hover="${hoverAttr(bookingHover(b))}">${b.overlap ? ic('alert') : ''}<span>${esc(b.project_name || 'Booking')}</span></button>`).join('');
        return `<div class="cal-day${cell.inMonth ? '' : ' is-out'}"><span class="num">${cell.day}</span>${chips}</div>`;
      }).join('');
      body = `<div class="cal-grid">${dow}${days}</div>`;
    }
    return `${topbar('Calendar', 'path')}<main class="page-main ops-page">${head}<div class="ops-filters">${filters}</div><div class="ops-hover-bar" data-idle="Hover a booking to see the job."><span>Hover a booking to see the job.</span></div>${body}</main>`;
  }

  function textInput(label, name, value, placeholder) {
    return `<label class="field"><b>${esc(label)}</b><input type="text" data-field="${name}" value="${esc(value || '')}" placeholder="${esc(placeholder || '')}"></label>`;
  }

  function areaInput(label, name, value) {
    return `<label class="field"><b>${esc(label)}</b><textarea data-field="${name}">${esc(value || '')}</textarea></label>`;
  }

  function dateInput(label, name, value) {
    return `<label class="field"><b>${esc(label)}</b><input type="date" data-field="${name}" value="${esc(value || '')}"></label>`;
  }

  function choiceInput(label, name, value, options) {
    const opts = options.map((opt) => `<option value="${esc(opt.value)}"${String(opt.value) === String(value || '') ? ' selected' : ''}>${esc(opt.label)}</option>`).join('');
    return `<label class="field"><b>${esc(label)}</b><select class="ops-select" data-field="${name}">${opts}</select></label>`;
  }

  function conflictInner(conflicts) {
    const lines = conflicts.map((b) => {
      const who = [b.person_name, b.equipment_name].filter(Boolean).join(' and ') || 'Crew';
      return esc(who) + ' is also booked ' + esc(b.start_us || usDate(b.start_date)) + ' – ' + esc(b.end_us || usDate(b.end_date)) + '.';
    }).join(' ');
    return `${opsStatus('Overlap')}<span>${lines}</span>`;
  }

  function conflictBox(conflicts) {
    if (!conflicts.length) return '<div class="ops-conflict-box" data-conflict-box hidden></div>';
    return `<div class="ops-conflict-box" data-conflict-box role="alert">${conflictInner(conflicts)}</div>`;
  }

  function draftConflicts(draft) {
    if (!draft.start_date || !draft.end_date || draft.start_date > draft.end_date) return [];
    return activeBookings().filter((b) => {
      if (draft.id && b.id === draft.id) return false;
      if (!rangesOverlap(draft.start_date, draft.end_date, b.start_date, b.end_date)) return false;
      const person = draft.person_id && draft.person_id === b.person_id;
      const equip = draft.equipment_id && draft.equipment_id === b.equipment_id;
      return person || equip;
    });
  }

  function readBookingDraft() {
    return {
      id: (formDraft && formDraft.id) || '',
      project_id: val('project_id'),
      site_location: val('site_location'),
      person_id: val('person_id'),
      equipment_id: val('equipment_id'),
      start_date: val('start_date'),
      end_date: val('end_date'),
      notes: val('notes'),
    };
  }

  function updateBookingConflict() {
    const box = document.querySelector('[data-conflict-box]');
    if (!box || sheet !== 'booking') return;
    const conflicts = draftConflicts(readBookingDraft());
    if (!conflicts.length) {
      box.hidden = true;
      box.innerHTML = '';
      return;
    }
    box.hidden = false;
    box.innerHTML = conflictInner(conflicts);
  }

  function optionList(blank, rows, idKey) {
    const key = idKey || 'id';
    return [{ value: '', label: blank }].concat(rows.map((row) => ({ value: row[key] || row.eid || row.id, label: row.name })));
  }

  function personChoices(selected) {
    const rows = roster('people').slice();
    const current = (model.people || []).find((row) => row.id === selected);
    if (current && current.archived && !rows.some((row) => row.id === current.id)) rows.push(current);
    return optionList('Unassigned', rows);
  }

  function equipmentChoices(selected) {
    const rows = roster('equipment').slice();
    const current = (model.equipment || []).find((row) => row.id === selected);
    if (current && current.archived && !rows.some((row) => row.id === current.id)) rows.push(current);
    return optionList('Unassigned', rows);
  }

  function openPerson(id) {
    const row = id ? (model.people || []).find((item) => item.id === id) : null;
    formDraft = row ? { id: row.id, name: row.name, role: row.role, phone: row.phone, home_base: row.home_base, notes: row.notes } : { id: '', name: '', role: '', phone: '', home_base: '', notes: '' };
    sheet = 'person-form';
    sheetError = '';
    focusSheet = true;
    render();
  }

  function openEquipment(id) {
    const row = id ? (model.equipment || []).find((item) => item.id === id) : null;
    formDraft = row ? { id: row.id, name: row.name, unit_id: row.unit_id, equipment_type: row.equipment_type, home_base: row.home_base, notes: row.notes } : { id: '', name: '', unit_id: '', equipment_type: '', home_base: '', notes: '' };
    shopOn = !!(row && row.in_shop);
    sheet = 'equipment-form';
    sheetError = '';
    focusSheet = true;
    render();
  }

  function openBooking(prefill) {
    const today = todayIso();
    formDraft = Object.assign({
      id: '',
      project_id: '',
      site_location: '',
      person_id: '',
      equipment_id: '',
      start_date: today,
      end_date: today,
      notes: '',
    }, prefill || {});
    sheet = 'booking';
    sheetError = '';
    focusSheet = true;
    render();
  }

  function openBookingEdit(id) {
    const row = (model.bookings || []).find((item) => item.id === id);
    if (!row) return;
    openBooking({
      id: row.id,
      project_id: row.project_id,
      site_location: row.site_location,
      person_id: row.person_id,
      equipment_id: row.equipment_id,
      start_date: row.start_date,
      end_date: row.end_date,
      notes: row.notes,
    });
  }

  function personFormBody() {
    const d = formDraft || {};
    const archive = d.id ? '<button class="btn" type="button" data-act="archive-record" data-kind="person">Archive</button>' : '';
    return `${textInput('Name', 'name', d.name, '')}${textInput('Role', 'role', d.role, 'For example, Operator')}${textInput('Phone', 'phone', d.phone, '')}${textInput('Home base', 'home_base', d.home_base, '')}${areaInput('Notes', 'notes', d.notes)}${sheetError ? sheetNotice(sheetError) : ''}<div class="end">${archive}<button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save-person">${ic('done')}<span>Save</span></button></div>`;
  }

  function equipmentFormBody() {
    const d = formDraft || {};
    const archive = d.id ? '<button class="btn" type="button" data-act="archive-record" data-kind="equipment">Archive</button>' : '';
    const toggle = `<button type="button" class="btn${shopOn ? ' is-on' : ''}" data-act="toggle-shop" aria-pressed="${shopOn ? 'true' : 'false'}">In shop</button>`;
    return `${textInput('Name', 'name', d.name, '')}${textInput('Unit ID', 'unit_id', d.unit_id, '04')}${textInput('Type', 'equipment_type', d.equipment_type, 'For example, Dozer')}${textInput('Home base', 'home_base', d.home_base, '')}<div class="field"><b>In shop</b>${toggle}</div>${areaInput('Notes', 'notes', d.notes)}${sheetError ? sheetNotice(sheetError) : ''}<div class="end">${archive}<button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save-equipment">${ic('done')}<span>Save</span></button></div>`;
  }

  function bookingFormBody() {
    const d = formDraft || {};
    const projects = [{ value: '', label: 'Choose a project' }].concat((model.projects || []).map((p) => ({ value: p.eid, label: p.name })));
    const remove = d.id ? '<button class="btn" type="button" data-act="remove-booking">Remove booking</button>' : '';
    const conflicts = draftConflicts(d);
    return `${conflictBox(conflicts)}${choiceInput('Project', 'project_id', d.project_id, projects)}${textInput('Site location', 'site_location', d.site_location, '')}${choiceInput('Person', 'person_id', d.person_id, personChoices(d.person_id))}${choiceInput('Equipment', 'equipment_id', d.equipment_id, equipmentChoices(d.equipment_id))}<div class="ops-dates">${dateInput('Start date', 'start_date', d.start_date)}${dateInput('End date', 'end_date', d.end_date)}</div>${areaInput('Notes', 'notes', d.notes)}${sheetError ? sheetNotice(sheetError) : ''}<div class="end">${remove}<button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save-booking">${ic('done')}<span>Save booking</span></button></div>`;
  }

  async function savePerson() {
    const body = { name: val('name'), role: val('role'), phone: val('phone'), home_base: val('home_base'), notes: val('notes') };
    if (!body.name) { showSheetError('Type a name.'); return; }
    const id = formDraft && formDraft.id;
    const res = id ? await rpc('edit_person', Object.assign({ id: id }, body)) : await rpc('add_person', body);
    if (!res.ok) { showSheetError((res && res.error) || 'Could not save.'); return; }
    sheet = null;
    if (!id && res.result && res.result.id) opsPerson = res.result.id;
    const made = !id && res.result ? res.result.id : '';
    formDraft = null;
    showToast(id ? 'Saved' : 'Person added', made ? async () => {
      await rpc('archive_person', { id: made, archived: true });
      await refresh();
    } : null);
    await refresh();
  }

  async function saveEquipment() {
    const body = { name: val('name'), unit_id: val('unit_id'), equipment_type: val('equipment_type'), home_base: val('home_base'), notes: val('notes'), in_shop: shopOn };
    if (!body.name) { showSheetError('Type a name.'); return; }
    const id = formDraft && formDraft.id;
    const res = id ? await rpc('edit_equipment', Object.assign({ id: id }, body)) : await rpc('add_equipment', body);
    if (!res.ok) { showSheetError((res && res.error) || 'Could not save.'); return; }
    sheet = null;
    if (!id && res.result && res.result.id) opsEquip = res.result.id;
    formDraft = null;
    showToast(id ? 'Saved' : 'Equipment added', null);
    await refresh();
  }

  async function saveBooking() {
    const draft = readBookingDraft();
    if (!draft.project_id) { showSheetError('Choose a project.'); return; }
    if (!draft.start_date || !draft.end_date) { showSheetError('Choose the start and end dates.'); return; }
    if (draft.start_date > draft.end_date) { showSheetError('The end date is before the start date.'); return; }
    const params = {
      project_id: draft.project_id,
      site_location: draft.site_location,
      person_id: draft.person_id,
      equipment_id: draft.equipment_id,
      start_date: draft.start_date,
      end_date: draft.end_date,
      notes: draft.notes,
    };
    const res = draft.id ? await rpc('edit_booking', Object.assign({ id: draft.id }, params)) : await rpc('add_booking', params);
    if (!res.ok) { showSheetError((res && res.error) || 'Could not save the booking.'); return; }
    const made = !draft.id && res.result ? res.result.id : '';
    sheet = null;
    formDraft = null;
    showToast('Saved', made ? async () => {
      await rpc('remove_booking', { id: made });
      await refresh();
    } : null);
    await refresh();
  }

  async function removeBookingNow() {
    const id = formDraft && formDraft.id;
    if (!id) return;
    const res = await rpc('remove_booking', { id: id });
    if (!res.ok) { showSheetError((res && res.error) || 'Could not remove the booking.'); return; }
    sheet = null;
    formDraft = null;
    showToast('Booking removed', async () => {
      await rpc('set_field', { entity: 'booking', eid: id, field: 'removed', value: false });
      await refresh();
    });
    await refresh();
  }

  async function archiveRecord(kind) {
    const id = formDraft && formDraft.id;
    if (!id) return;
    const method = kind === 'equipment' ? 'archive_equipment' : 'archive_person';
    const res = await rpc(method, { id: id, archived: true });
    if (!res.ok) { showSheetError((res && res.error) || 'Could not archive.'); return; }
    sheet = null;
    formDraft = null;
    showToast('Archived', async () => {
      await rpc(method, { id: id, archived: false });
      await refresh();
    });
    await refresh();
  }

  function bindOpsHover() {
    const bar = document.querySelector('.ops-hover-bar');
    if (!bar) return;
    const idle = bar.getAttribute('data-idle') || 'Hover a row to see the details.';
    const reset = () => {
      bar.classList.remove('is-active', 'is-conflict');
      bar.innerHTML = '<span>' + esc(idle) + '</span>';
    };
    document.querySelectorAll('[data-hover]').forEach((el) => {
      const show = () => {
        let payload = null;
        try { payload = JSON.parse(el.getAttribute('data-hover') || ''); } catch (err) { payload = null; }
        if (!payload) return;
        bar.classList.add('is-active');
        bar.classList.toggle('is-conflict', !!payload.conflict);
        bar.innerHTML = hoverHtml(payload);
      };
      el.addEventListener('mouseenter', show);
      el.addEventListener('focus', show);
      el.addEventListener('mouseleave', reset);
      el.addEventListener('blur', reset);
    });
  }

  function onBookingField(e) {
    if (sheet !== 'booking' || !e.target.closest || !e.target.closest('.sheet')) return;
    const field = e.target.dataset ? e.target.dataset.field : '';
    if (field === 'project_id') {
      const picked = (model.projects || []).find((row) => row.eid === e.target.value);
      const site = document.querySelector('.sheet [data-field="site_location"]');
      if (picked && site) site.value = picked.site || picked.location_text || '';
    }
    updateBookingConflict();
  }

  function sheetHtml() {
    if (!sheet) return '';
    const err = sheetError ? sheetNotice(sheetError) : '';
    let body = '';
    let title = 'New project';
    if (sheet === 'person-form') {
      title = formDraft && formDraft.id ? 'Edit person' : 'Add person';
      body = personFormBody();
    } else if (sheet === 'equipment-form') {
      title = formDraft && formDraft.id ? 'Edit equipment' : 'Add equipment';
      body = equipmentFormBody();
    } else if (sheet === 'booking') {
      title = formDraft && formDraft.id ? 'Edit booking' : 'Add booking';
      body = bookingFormBody();
    } else if (sheet === 'new') {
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
      body = `${field('What is due', 'title', 'For example, Next study due')}${field('Date', 'date', 'Year, month, day')}<span class="sec">Year, month, day. For example 2026-12-14.</span>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'location') {
      title = 'Location';
      const p = findProject();
      const preset = p && p.location_text ? p.location_text : (p && typeof p.lat === 'number' ? `${p.lat}, ${p.lon}` : '');
      body = `<label class="field"><b>Address or coordinates</b><input type="text" data-field="where" placeholder="For example, 39.74, -105.00" value="${esc(preset)}"></label><span class="sec">Paste from Google Maps, or type two numbers like 43.05, -106.59.</span>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'bond') {
      title = 'Cleanup bond';
      body = `${field('Who holds the bond', 'bond_holder', '')}${field('Bond type', 'bond_type', '')}${field('Amount', 'bond_amount', 'Type what is written down')}${field('Date posted', 'bond_posted', '')}<span class="sec">Kept exactly as you type it. Nothing is calculated.</span>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'person') {
      title = 'Person or machine';
      body = `${field('Role', 'role', 'For example, Operator')}${field('Name', 'name', '')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'approval') {
      title = 'Approval';
      body = `${field('Approval name', 'title', 'For example, Permit to drill')}${field('Who issues it', 'issuer', '')}${field('Date needed', 'needed_by', 'Year, month, day')}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
    } else if (sheet === 'pair-label') {
      const current = pairMode === 'edit' ? ((findPair(pairEid) || {}).label || '') : '';
      title = pairMode === 'edit' ? 'Edit label' : 'Add a pair';
      const action = pairMode === 'edit' ? 'Save' : 'Add a pair';
      body = `<label class="field"><b>Label</b><input type="text" data-field="label" placeholder="For example, North pad slope" value="${esc(current)}"></label><span class="sec">Optional. A short name for this pair.</span>${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>${action}</span></button></div>`;
    } else if (sheet === 'pair-photo') {
      title = pairSide === 'after' ? 'After photo' : 'Before photo';
      body = `${photoSlot()}${err}<div class="end"><button class="btn" type="button" data-act="close-sheet">Cancel</button><button class="btn main" type="button" data-act="save">${ic('done')}<span>Save</span></button></div>`;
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
    return `<div class="scrim" data-kind="${esc(sheet)}" data-act="close-sheet-bg"><div class="sheet" role="dialog" aria-modal="true" aria-labelledby="qc-h">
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
    const keepSheet = !!(sheet && scrim && scrim.getAttribute('data-kind') === sheet);
    if (keepSheet) scrim.remove();
    const pages = { home, project: projectPage, coming, photos: photosPage, settings, people: peoplePage, equipment: equipmentPage, calendar: calendarPage };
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
      if (input) input.focus();
      else if (sheet === 'pair-photo') {
        const pick = document.querySelector('.sheet [data-act="pick"]');
        if (pick) pick.focus();
        else if (mainBtn) mainBtn.focus();
      } else if ((sheet === 'move' || sheet === 'remove-pair') && mainBtn) mainBtn.focus();
    }
    searchFocused = false;
    focusSheet = false;
    bindPhotoFallback();
    paintMapIfNeeded();
    bindOpsHover();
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
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
    if (!m) return null;
    const y = +m[1];
    const mo = +m[2];
    const d = +m[3];
    if (mo < 1 || mo > 12 || d < 1 || d > 31) return null;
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
      if (!due) { showSheetError('Use a date like 2026-12-14.'); return; }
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

  async function savePairLabel() {
    const text = val('label');
    if (text.length > 200) { showSheetError('Use a shorter label.'); return; }
    if (pairMode !== 'edit') {
      await rpc('migrate_pairs', {});
      const made = await rpc('create', {
        entity: 'pair',
        fields: { project_id: pid, label: text, created_ms: Date.now() },
      });
      if (!made.ok) { showSheetError('Could not add the pair.'); return; }
      const eid = made.result.eid;
      sheet = null;
      showToast('Pair added', async () => {
        await rpc('set_field', { entity: 'pair', eid, field: '_deleted', value: true });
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
    if (!pendingPhoto) { showSheetError('Choose a photo.'); return; }
    const side = pairSide === 'after' ? 'after' : 'before';
    const field = side === 'after' ? 'after_eid' : 'before_eid';
    const existing = findPair(pairEid);
    const prev = existing && existing[side] && existing[side].eid ? existing[side].eid : '';
    const eid = await materializePair(pairEid);
    if (!eid) { showSheetError('Choose a photo.'); return; }
    const saved = await rpc('save_pending_photo', { project_eid: pid, tz_offset_min: tzOff() });
    if (!saved.ok) { showSheetError('Choose a photo.'); return; }
    pendingPhoto = null;
    const wrote = await rpc('set_field', { entity: 'pair', eid, field, value: saved.result.eid });
    if (!wrote.ok) { showSheetError('Choose a photo.'); return; }
    const photoEid = saved.result.eid;
    sheet = null;
    showToast('Photo saved', async () => {
      await rpc('set_field', { entity: 'pair', eid, field, value: prev || null });
      await rpc('set_field', { entity: 'photo', eid: photoEid, field: '_deleted', value: true });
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
    if (['fold', 'unfold', 'menu', 'retry', 'undo', 'create', 'close-sheet', 'close-sheet-bg', 'pick', 'save', 'mark-done', 'add-photo', 'prompt', 'caption', 'directions', 'phase', 'confirm-phase', 'add-pair', 'edit-pair', 'pair-photo', 'remove-pair', 'confirm-remove-pair', 'people-filter', 'equip-filter', 'select-person', 'select-equip', 'add-person', 'edit-person', 'add-equipment', 'edit-equipment', 'book-person', 'book-equip', 'book-project', 'new-booking', 'edit-booking', 'cal-prev', 'cal-next', 'cal-mode', 'save-person', 'save-equipment', 'save-booking', 'remove-booking', 'archive-record', 'toggle-shop'].includes(act)) {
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
    if (act === 'pick') {
      rpc('pick_photo', {}).then((res) => {
        if (res.ok && res.result && res.result.picked) rememberPhoto(res.result);
      });
    }
    if (act === 'create') createProject();
    if (act === 'save') saveSheet();
    if (act === 'phase') askPhase(Number(el.dataset.phase));
    if (act === 'confirm-phase') confirmPhase();
    if (act === 'add-pair') {
      pairMode = 'add';
      pairEid = '';
      pairSide = 'before';
      openPrompt('pair-label');
    }
    if (act === 'edit-pair') {
      pairMode = 'edit';
      pairEid = el.dataset.pair || '';
      openPrompt('pair-label');
    }
    if (act === 'pair-photo') {
      pairEid = el.dataset.pair || '';
      pairSide = el.dataset.side === 'after' ? 'after' : 'before';
      openPrompt('pair-photo');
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
    if (act === 'people-filter') { peopleFilter = el.dataset.status || 'All'; render(); }
    if (act === 'equip-filter') { equipFilter = el.dataset.status || 'All'; render(); }
    if (act === 'select-person') { opsPerson = el.dataset.id || ''; render(); }
    if (act === 'select-equip') { opsEquip = el.dataset.id || ''; render(); }
    if (act === 'add-person') openPerson();
    if (act === 'edit-person') openPerson(el.dataset.id || opsPerson);
    if (act === 'add-equipment') openEquipment();
    if (act === 'edit-equipment') openEquipment(el.dataset.id || opsEquip);
    if (act === 'book-person') openBooking({ person_id: el.dataset.id || opsPerson });
    if (act === 'book-equip') openBooking({ equipment_id: el.dataset.id || opsEquip });
    if (act === 'book-project') {
      const project = findProject();
      openBooking(project ? { project_id: project.eid, site_location: project.site || project.location_text || '' } : {});
    }
    if (act === 'new-booking') openBooking();
    if (act === 'edit-booking') openBookingEdit(el.dataset.id || '');
    if (act === 'cal-prev') { calCursor = shiftMonth(calendarCursor(), -1); render(); }
    if (act === 'cal-next') { calCursor = shiftMonth(calendarCursor(), 1); render(); }
    if (act === 'cal-mode') { calMode = el.dataset.mode === 'list' ? 'list' : 'month'; render(); }
    if (act === 'save-person') savePerson();
    if (act === 'save-equipment') saveEquipment();
    if (act === 'save-booking') saveBooking();
    if (act === 'remove-booking') removeBookingNow();
    if (act === 'archive-record') archiveRecord(el.dataset.kind || 'person');
    if (act === 'toggle-shop') {
      shopOn = !shopOn;
      el.setAttribute('aria-pressed', shopOn ? 'true' : 'false');
      el.classList.toggle('is-on', shopOn);
    }
  });

  document.addEventListener('input', (e) => {
    if (e.target.matches && e.target.matches('.search input')) {
      search = e.target.value;
      searchFocused = true;
      render();
    }
    onBookingField(e);
    if (e.target.dataset && e.target.dataset.act === 'ba') {
      const pair = e.target.closest('.pair');
      const box = pair ? pair.querySelector('.ba') : document.querySelector('.ba');
      if (box) box.style.setProperty('--cut', e.target.value + '%');
    }
  });

  document.addEventListener('change', (e) => {
    const field = e.target.dataset && e.target.dataset.field;
    if (field === 'cal-project') { calProject = e.target.value; render(); return; }
    if (field === 'cal-person') { calPerson = e.target.value; render(); return; }
    if (field === 'cal-equip') { calEquip = e.target.value; render(); return; }
    onBookingField(e);
  });

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && sheet && e.target.tagName === 'INPUT' && e.target.closest && e.target.closest('.sheet')) {
      e.preventDefault();
      if (sheet === 'person-form') savePerson();
      else if (sheet === 'equipment-form') saveEquipment();
      else if (sheet === 'booking') saveBooking();
      return;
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
