'use strict';
const $ = (s, r = document) => r.querySelector(s);
let st = { connected: false, models: {}, devices: [] };
const post = (url, body) => fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
const input = (device, type, position, extra = {}) => post('/api/input', { device, type, position, ...extra });

function render() {
  $('#status').className = st.connected ? 'on' : '';
  $('#status').textContent = 'OpenDeck: ' + (st.connected ? 'verbunden' : 'getrennt');
  const sel = $('#model');
  if (!sel.options.length) for (const [k, v] of Object.entries(st.models)) sel.add(new Option(v, k));
  const main = $('#main');
  main.replaceChildren();
  if (!st.devices.length) {
    main.innerHTML = '<p class="empty">Noch kein Gerät.<br>Modell wählen und „Gerät hinzufügen“ klicken.</p>';
    return;
  }
  for (const d of st.devices) main.append(deviceEl(d));
}

function deviceEl(d) {
  const el = document.createElement('section');
  el.className = 'device'; el.dataset.id = d.id;
  el.innerHTML = `<div class="title"><span>${d.name}</span><button title="Entfernen">✕</button></div><div class="screen"></div>`;
  $('button', el).onclick = () => post('/api/devices/remove', { id: d.id });
  const screen = $('.screen', el);
  setBrightness(screen, d.brightness);

  const encRow = () => {
    const row = document.createElement('div'); row.className = 'encoders' + (d.encoderDisplays ? ' strip' : '');
    row.style.width = `${d.cols * d.keyPx + (d.cols - 1) * 10}px`;
    for (let i = 0; i < d.encoders; i++) row.append(encoderEl(d, i));
    return row;
  };
  if (d.encoders && !d.encoderDisplays) screen.append(encRow());
  const grid = document.createElement('div'); grid.className = 'keys';
  const k = d.keyPx;
  grid.style.gridTemplateColumns = `repeat(${d.cols}, ${k}px)`;
  grid.style.gridAutoRows = `${k}px`;
  grid.style.setProperty('--btn', `${Math.round(k * 0.7)}px`);
  for (let p = 0; p < d.rows * d.cols; p++) {
    const b = document.createElement('button');
    b.className = 'key' + (p < d.lcdKeys ? '' : ' plain'); b.dataset.pos = p;
    if (p < d.lcdKeys) { b.innerHTML = `<span class="idx">${p}</span>`; if (d.images[p]) b.style.backgroundImage = `url("${d.images[p]}")`; }
    bindPress(b, () => input(d.id, 'keyDown', p), () => input(d.id, 'keyUp', p));
    grid.append(b);
  }
  screen.append(grid);
  if (d.encoders && d.encoderDisplays) screen.append(encRow());
  const hint = document.createElement('div'); hint.className = 'hint';
  hint.textContent = d.encoders ? 'Drehregler: Mausrad oder ◀ ▶ · Klick = Drücken' : '';
  screen.append(hint);
  return el;
}

function encoderEl(d, i) {
  const wrap = document.createElement('div'); wrap.className = 'enc';
  if (d.encoderDisplays) {
    const tile = document.createElement('div'); tile.className = 'tile'; tile.dataset.pos = i;
    if (d.encImages[i]) tile.style.backgroundImage = `url("${d.encImages[i]}")`;
    wrap.append(tile);
  }
  const knob = document.createElement('div'); knob.className = 'knob'; knob.title = `Encoder ${i}`;
  let angle = 0;
  const turn = (t) => { angle += t * 20; knob.style.transform = `rotate(${angle}deg)`; input(d.id, 'encoderChange', i, { ticks: t }); };
  bindPress(knob, () => { knob.classList.add('down'); input(d.id, 'encoderDown', i); }, () => { knob.classList.remove('down'); input(d.id, 'encoderUp', i); });
  knob.addEventListener('wheel', (e) => { e.preventDefault(); turn(e.deltaY < 0 ? 1 : -1); }, { passive: false });
  const rot = document.createElement('div'); rot.className = 'rot';
  const l = Object.assign(document.createElement('button'), { textContent: '◀', onclick: () => turn(-1) });
  const r = Object.assign(document.createElement('button'), { textContent: '▶', onclick: () => turn(1) });
  rot.append(l, r);
  wrap.append(knob, rot);
  return wrap;
}

// Down/Up zuverlässig auch beim Verlassen des Elements (kein "hängender" Tastendruck).
function bindPress(el, down, up) {
  let pressed = false;
  el.addEventListener('pointerdown', (e) => { if (e.button) return; el.setPointerCapture(e.pointerId); pressed = true; el.classList.add('down'); down(); });
  const end = () => { if (!pressed) return; pressed = false; el.classList.remove('down'); up(); };
  el.addEventListener('pointerup', end); el.addEventListener('pointercancel', end);
}

function setBrightness(screen, b) { screen.style.opacity = 0.25 + 0.75 * (b / 100); screen.style.filter = b === 0 ? 'brightness(.3)' : ''; }

const es = new EventSource('/api/events');
es.addEventListener('state', (e) => { st = JSON.parse(e.data); render(); });
es.addEventListener('image', (e) => {
  const m = JSON.parse(e.data); const dev = st.devices.find((x) => x.id === m.device); if (!dev) return;
  const root = $(`.device[data-id="${CSS.escape(m.device)}"]`);
  const apply = (sel, store, p, img) => { const k = root && $(`${sel}[data-pos="${p}"]`, root); if (img) store[p] = img; else delete store[p]; if (k) k.style.backgroundImage = img ? `url("${img}")` : ''; };
  const keys = (p, img) => apply('.key', dev.images, p, img), tiles = (p, img) => apply('.tile', dev.encImages, p, img);
  if (m.position === null) { for (const p of Object.keys(dev.images)) keys(p, null); for (const p of Object.keys(dev.encImages)) tiles(p, null); }
  else if (m.controller === 'Encoder') tiles(m.position, m.image); else keys(m.position, m.image);
});
es.addEventListener('brightness', (e) => {
  const m = JSON.parse(e.data); const dev = st.devices.find((x) => x.id === m.device); if (dev) dev.brightness = m.brightness;
  const root = $(`.device[data-id="${CSS.escape(m.device)}"] .screen`); if (root) setBrightness(root, m.brightness);
});
$('#add').onclick = () => post('/api/devices/add', { model: $('#model').value });
