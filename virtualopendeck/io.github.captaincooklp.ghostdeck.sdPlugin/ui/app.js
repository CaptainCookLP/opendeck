'use strict';
const $ = (s, r = document) => r.querySelector(s);
const el = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html) e.innerHTML = html; return e; };
// Englisch, außer der Browser steht auf Deutsch
const I18N = {
  en: { devices: 'Devices', model: 'Model', add: 'Add', numbers: 'Numbers', connected: 'connected', disconnected: 'disconnected',
        remove: 'Remove device', empty: 'No device yet.<br>Choose a model above and click “Add”.',
        dials: 'Dials: drag the ring or use the mouse wheel to rotate · click the cap to press', keys: 'Click or hold the keys',
        key: 'Key {n}', dial: 'Dial {n}', press: 'Press dial {n}' },
  de: { devices: 'Geräte', model: 'Modell', add: 'Hinzufügen', numbers: 'Nummern', connected: 'verbunden', disconnected: 'getrennt',
        remove: 'Gerät entfernen', empty: 'Noch kein Gerät.<br>Modell oben wählen und „Hinzufügen“ klicken.',
        dials: 'Drehregler: Ring ziehen oder Mausrad = drehen · Kappe klicken = drücken', keys: 'Tasten klicken oder gedrückt halten',
        key: 'Taste {n}', dial: 'Drehregler {n}', press: 'Drehregler {n} drücken' },
};
const lang = navigator.language.toLowerCase().startsWith('de') ? 'de' : 'en';
const tr = (k, n) => I18N[lang][k].replace('{n}', n);
document.documentElement.lang = lang;
document.querySelectorAll('[data-i18n]').forEach((e) => { e.textContent = tr(e.dataset.i18n); });
document.querySelectorAll('[data-i18n-label]').forEach((e) => { e.setAttribute('aria-label', tr(e.dataset.i18nLabel)); });
let st = { connected: false, models: {}, devices: [] };
let current = localStorage.getItem('vd.current');
const post = (url, body) => fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
const input = (device, type, position, extra = {}) => post('/api/input', { device, type, position, ...extra });
const cur = () => st.devices.find((d) => d.id === current);

function render() {
  const pill = $('#status');
  pill.className = 'pill' + (st.connected ? ' on' : '');
  pill.textContent = 'OpenDeck ' + tr(st.connected ? 'connected' : 'disconnected');
  const sel = $('#model');
  if (!sel.options.length) for (const [k, v] of Object.entries(st.models)) sel.add(new Option(v, k));
  if (!cur()) current = st.devices[0]?.id;
  if (current) localStorage.setItem('vd.current', current);

  const tabs = $('#tabs'); tabs.replaceChildren();
  for (const d of st.devices) {
    const t = el('div', 'tab' + (d.id === current ? ' on' : ''), `<span>${d.name}</span>`);
    t.onclick = () => { current = d.id; render(); };
    const x = el('button', 'x', '✕'); x.title = tr('remove');
    x.onclick = (e) => { e.stopPropagation(); post('/api/devices/remove', { id: d.id }); };
    t.append(x); tabs.append(t);
  }
  const stage = $('#stage'); stage.replaceChildren();
  const d = cur();
  if (!d) { stage.append(el('p', 'empty', tr('empty'))); return; }
  const wrap = el('div', 'zoomwrap');
  wrap.append(deckEl(d), el('div', 'caption', tr(d.encoders ? 'dials' : 'keys')));
  stage.append(wrap);
}

function deckEl(d) {
  const deck = el('div', 'deck');
  deck.dataset.id = d.id;
  deck.style.setProperty('--k', d.keyPx + 'px');
  deck.style.setProperty('--cols', d.cols);
  deck.style.setProperty('--enc', d.encoders || 1);
  deck.append(el('div', 'label', `<b>AJAZZ</b><span>${d.name.replace('Ajazz ', '')}</span>`));
  const screen = el('div', 'screen'); deck.append(screen);
  setBrightness(screen, d.brightness);

  const knobs = () => {
    const row = el('div', 'knobs' + (d.encoderDisplays ? '' : ' top'));
    row.style.width = `${d.cols * d.keyPx + (d.cols - 1) * 12}px`;
    for (let i = 0; i < d.encoders; i++) row.append(encoderEl(d, i));
    return row;
  };
  if (d.encoders && !d.encoderDisplays) screen.append(knobs());

  const grid = el('div', 'keys');
  for (let p = 0; p < d.rows * d.cols; p++) {
    const lcd = p < d.lcdKeys;
    const b = el('button', 'key' + (lcd ? '' : ' btn'));
    b.dataset.pos = p; b.title = tr('key', p);
    b.innerHTML = lcd ? `<span class="lcd"${d.images[p] ? ` style="background-image:url('${d.images[p]}')"` : ''}></span><span class="n">${p}</span>` : `<span class="n">${p}</span>`;
    bindPress(b, () => input(d.id, 'keyDown', p), () => input(d.id, 'keyUp', p));
    grid.append(b);
  }
  screen.append(grid);

  if (d.encoders && d.encoderDisplays) {
    const w = `${d.cols * d.keyPx + (d.cols - 1) * 12}px`;
    const strip = el('div', 'strip'); strip.style.width = w;
    for (let i = 0; i < d.encoders; i++) {
      const s = el('div', 'seg'); s.dataset.pos = i;
      if (d.encImages[i]) s.style.backgroundImage = `url("${d.encImages[i]}")`;
      strip.append(s);
    }
    screen.append(strip, knobs());
  }
  return deck;
}

function encoderEl(d, i) {
  const wrap = el('div', 'enc');
  const knob = el('div', 'knob'); knob.title = tr('dial', i);
  const ring = el('div', 'ring'); const cap = el('button', 'cap'); cap.title = tr('press', i);
  knob.append(ring, cap);
  let angle = 0;
  const turn = (t) => { angle += t * 18; ring.style.transform = `rotate(${angle}deg)`; input(d.id, 'encoderChange', i, { ticks: t }); };
  bindPress(cap, () => input(d.id, 'encoderDown', i), () => input(d.id, 'encoderUp', i));
  // Ring ziehen = drehen (alle 14 px ein Tick)
  let x0 = null, acc = 0;
  knob.addEventListener('pointerdown', (e) => { if (e.target === cap) return; knob.setPointerCapture(e.pointerId); x0 = e.clientX; acc = 0; });
  knob.addEventListener('pointermove', (e) => {
    if (x0 === null) return; acc += (e.clientX - x0); x0 = e.clientX;
    while (Math.abs(acc) >= 14) { const t = Math.sign(acc); turn(t); acc -= t * 14; }
  });
  const stop = () => { x0 = null; };
  knob.addEventListener('pointerup', stop); knob.addEventListener('pointercancel', stop);
  knob.addEventListener('wheel', (e) => { e.preventDefault(); turn(e.deltaY < 0 ? 1 : -1); }, { passive: false });
  const step = el('div', 'step');
  const l = el('button', '', '◀'), r = el('button', '', '▶');
  l.onclick = () => turn(-1); r.onclick = () => turn(1);
  step.append(l, r);
  wrap.append(knob, step);
  return wrap;
}

// Down/Up zuverlässig auch beim Verlassen des Elements (kein "hängender" Tastendruck).
function bindPress(node, down, up) {
  let pressed = false;
  node.addEventListener('pointerdown', (e) => { if (e.button) return; e.stopPropagation(); node.setPointerCapture(e.pointerId); pressed = true; node.classList.add('down'); down(); });
  const end = () => { if (!pressed) return; pressed = false; node.classList.remove('down'); up(); };
  node.addEventListener('pointerup', end); node.addEventListener('pointercancel', end);
}

function setBrightness(screen, b) { screen.style.opacity = 0.3 + 0.7 * (b / 100); screen.style.filter = b === 0 ? 'brightness(.3)' : ''; }

// ---- Live-Updates ----
const es = new EventSource('/api/events');
es.addEventListener('state', (e) => { st = JSON.parse(e.data); render(); });
// Port wurde über die Einstellungs-Taste geändert: auf die neue Adresse wechseln
es.addEventListener('moved', (e) => { es.close(); location.href = JSON.parse(e.data).url; });
es.addEventListener('image', (e) => {
  const m = JSON.parse(e.data); const dev = st.devices.find((x) => x.id === m.device); if (!dev) return;
  const root = d_root(m.device);
  const apply = (sel, store, p, img) => {
    if (img) store[p] = img; else delete store[p];
    const n = root && $(`${sel}[data-pos="${p}"]`, root); if (!n) return;
    (sel === '.key' ? $('.lcd', n) : n).style.backgroundImage = img ? `url("${img}")` : '';
  };
  const keys = (p, img) => apply('.key', dev.images, p, img), segs = (p, img) => apply('.seg', dev.encImages, p, img);
  if (m.position === null) { for (const p of Object.keys(dev.images)) keys(p, null); for (const p of Object.keys(dev.encImages)) segs(p, null); }
  else if (m.controller === 'Encoder') segs(m.position, m.image); else keys(m.position, m.image);
});
es.addEventListener('brightness', (e) => {
  const m = JSON.parse(e.data); const dev = st.devices.find((x) => x.id === m.device); if (dev) dev.brightness = m.brightness;
  const root = d_root(m.device); if (root) setBrightness($('.screen', root), m.brightness);
});
const d_root = (id) => $(`.deck[data-id="${CSS.escape(id)}"]`);

// ---- Kopfleiste ----
$('#add').onclick = async () => { const before = new Set(st.devices.map((d) => d.id)); await post('/api/devices/add', { model: $('#model').value }); setTimeout(() => { const n = st.devices.find((d) => !before.has(d.id)); if (n) { current = n.id; render(); } }, 150); };
const applyView = () => {
  document.body.classList.toggle('nums', $('#nums').checked);
  document.documentElement.style.setProperty('--zoom', $('#zoom').value / 100);
  localStorage.setItem('vd.view', JSON.stringify({ nums: $('#nums').checked, zoom: $('#zoom').value }));
};
try { const v = JSON.parse(localStorage.getItem('vd.view')); if (v) { $('#nums').checked = v.nums; $('#zoom').value = v.zoom; } } catch {}
$('#nums').onchange = applyView; $('#zoom').oninput = applyView; applyView();
