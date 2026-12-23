'use strict';
// VirtualOpenDeck – OpenDeck-Geräteplugin.
// Registriert virtuelle Ajazz-Controller bei OpenDeck und stellt sie über eine
// lokale Weboberfläche (http://127.0.0.1:8765) dar und bedienbar.
const fs = require('fs');
const path = require('path');
const http = require('http');
const { MODELS } = require('./lib/models');
const { WsClient } = require('./lib/ws-client');

const NAMESPACE = 'vd'; // muss DeviceNamespace im Manifest entsprechen
// Geräte und Port liegen in den globalen Einstellungen des Plugins bei OpenDeck (settings/<Plugin>.json im
// Konfigurationsordner). Den Plugin-Ordner ersetzt OpenDeck bei jedem Update. Die beiden Dateien dort nutzt
// nur noch --standalone, Dateien aus Version 0.2.0 und älter werden einmalig übernommen.
const CONFIG = process.env.VIRTUAL_DECK_CONFIG || path.join(__dirname, 'devices.json');
const SETTINGS = path.join(path.dirname(CONFIG), 'settings.json'); // { port }
const PROFILES = path.join(__dirname, '..', '..', 'profiles'); // Profile von OpenDeck
const SETTINGS_ACTION = 'dev.virtualopendeck.settings'; // Taste „Settings“
const UI_DIR = path.join(__dirname, 'ui');

// ---- Argumente (OpenDeck: -port N -pluginUUID X -registerEvent Y -info Z) ----
const argv = process.argv.slice(2);
const arg = (n) => { const i = argv.indexOf('-' + n); return i >= 0 ? argv[i + 1] : undefined; };
const standalone = argv.includes('--standalone');
const validPort = (p) => Number.isInteger(p) && p >= 1024 && p <= 65535;
const settings = {}; // { port }, nur wenn über die Einstellungs-Taste gesetzt
// Reihenfolge: über die Einstellungs-Taste gespeicherter Port > VIRTUAL_DECK_PORT > -uiPort > 8765
let uiPort = Number(process.env.VIRTUAL_DECK_PORT || arg('uiPort') || 8765);

// ---- Zustand ----
/** id -> { id, model, images: {pos: dataUrl}, brightness } */
const devices = new Map();
let counter = 0;
let ws = null;
let onGlobalSettings = null;
let connected = standalone;

const readFile = (file) => { try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch { return null; } };

/** Geräte anhand der Profile, die OpenDeck je Geräte-ID (vd-<Modell>-<Nr>) auch nach einem Update behält. */
function devicesFromProfiles() {
  let names; try { names = fs.readdirSync(PROFILES); } catch { return []; }
  const found = new Map();
  for (const name of names) {
    const [, id, model, n] = /^(vd-([a-z0-9]+)-(\d+))(?:\.json)?$/.exec(name) || [];
    if (id && MODELS[model]) found.set(id, { id, model, n: Number(n) });
  }
  return [...found.values()].sort((a, b) => a.n - b.n).map(({ id, model }) => ({ id, model }));
}

/** Übernimmt den gespeicherten Stand und startet die Weboberfläche. `stored`: globale Einstellungen, sonst null. */
async function start(stored) {
  const fileDevices = readFile(CONFIG), filePort = readFile(SETTINGS)?.port;
  // Dateien im Plugin-Ordner gehen vor: Sie stammen von einer alten Version oder wurden von Hand zurückgelegt.
  const imported = !standalone && (Array.isArray(fileDevices) || validPort(filePort));
  const known = Array.isArray(fileDevices) ? fileDevices : stored?.devices;
  const list = Array.isArray(known) ? known : standalone ? [] : devicesFromProfiles();
  const port = validPort(filePort) ? filePort : stored?.port;
  if (validPort(port)) uiPort = settings.port = port;
  await listen(uiPort);
  for (const m of list) if (m && MODELS[m.model] && typeof m.id === 'string') addDevice(m.model, m.id, false);
  if (stored && (imported || !Array.isArray(stored.devices))) save();
  if (stored && imported) {
    // Nur einmal übernehmen, sonst würden spätere Änderungen beim nächsten Start überschrieben.
    for (const f of [CONFIG, SETTINGS]) try { fs.renameSync(f, f + '.imported'); } catch { /* nicht vorhanden */ }
  }
  if (!standalone && devices.size === 0) send({ event: 'openUrl', payload: { url: uiUrl() } });
  updateSettingsKeys();
}

function save() {
  const list = [...devices.values()].map((d) => ({ id: d.id, model: d.model }));
  if (!standalone) return send({ event: 'setGlobalSettings', context: arg('pluginUUID'), payload: { ...settings, devices: list } });
  try {
    fs.writeFileSync(CONFIG, JSON.stringify(list, null, 2));
    if (settings.port) fs.writeFileSync(SETTINGS, JSON.stringify(settings, null, 2));
  } catch (e) { console.error('Could not save devices and port:', e.message); }
}

function describe(d) {
  const m = MODELS[d.model];
  return { id: d.id, model: d.model, name: m.name, family: m.family, rows: m.rows, cols: m.cols,
    encoders: m.encoders, lcdKeys: m.lcdKeys, keyPx: m.keyPx, encoderDisplays: m.encoderDisplays,
    images: d.images, encImages: d.encImages, brightness: d.brightness };
}
const state = () => ({ connected, models: Object.fromEntries(Object.entries(MODELS).map(([k, v]) => [k, v.name])),
  devices: [...devices.values()].map(describe) });

// ---- OpenDeck-Verbindung ----
function send(obj) { if (ws) ws.send(JSON.stringify(obj)); }

function addDevice(model, id, persist = true) {
  if (!id) {
    do { counter++; id = `${NAMESPACE}-${model}-${counter}`; } while (devices.has(id));
  } else {
    const n = Number(id.split('-').pop());
    if (n > counter) counter = n;
  }
  const d = { id, model, images: {}, encImages: {}, brightness: 100 };
  devices.set(id, d);
  registerWithOpenDeck(d);
  if (persist) save();
  return d;
}
function removeDevice(id) {
  if (!devices.delete(id)) return false;
  send({ event: 'deregisterDevice', payload: id });
  save();
  return true;
}
function registerWithOpenDeck(d) {
  if (!ws || !ws.open) return;
  const m = MODELS[d.model];
  send({ event: 'registerDevice', payload: { id: d.id, name: m.name, rows: m.rows, columns: m.cols,
    encoders: m.encoders, touchpoints: 0, infobars: 0, type: m.type } });
}

function onOpenDeckMessage(text) {
  let e; try { e = JSON.parse(text); } catch { return; }
  const d = devices.get(e.device);
  switch (e.event) {
    case 'setImage': {
      if (!d) return;
      const enc = e.controller === 'Encoder';
      const store = enc ? d.encImages : d.images;
      if (e.position == null) { d.images = {}; d.encImages = {}; }   // ganzes Gerät leeren
      else if (e.image) store[e.position] = e.image;
      else delete store[e.position];
      broadcast('image', { device: d.id, controller: e.position == null ? null : (enc ? 'Encoder' : 'Keypad'),
        position: e.position ?? null, image: e.image ?? null });
      break;
    }
    case 'setBrightness':
      if (!d) return;
      d.brightness = e.brightness;
      broadcast('brightness', { device: d.id, brightness: d.brightness });
      break;
    case 'didReceiveGlobalSettings':
      onGlobalSettings?.(e.payload?.settings || {});
      break;
    default:
      if (e.action === SETTINGS_ACTION) onSettingsAction(e);
  }
}

// ---- Taste „Settings“ (Aktion im OpenDeck-Aktionsmenü) ----
/** context -> true; alle sichtbaren Einstellungs-Tasten */
const settingsKeys = new Set();
const uiUrl = () => `http://127.0.0.1:${uiPort}/`;
const piState = (extra = {}) => ({ type: 'state', port: uiPort, saved: validPort(settings.port) ? settings.port : null, url: uiUrl(), ...extra });
function toPI(context, payload) { send({ event: 'sendToPropertyInspector', action: SETTINGS_ACTION, context, payload }); }
const DECK_ICON = '<rect x="2" y="3" width="20" height="18" rx="3"/><path d="M7 8h.01M12 8h.01M17 8h.01" stroke-width="3.2"/><circle cx="8" cy="15.3" r="2.2"/><circle cx="16" cy="15.3" r="2.2"/>';
/** Tastenbild im gemeinsamen Design der Plugins: Icon, Wert, Bezeichnung. */
function keyImage() {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144"><rect width="144" height="144" fill="#14161b"/>'
    + `<g transform="translate(12 12) scale(1.4167)" fill="none" stroke="#84adff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${DECK_ICON}</g>`
    + `<g font-family="sans-serif"><text x="12" y="86" font-size="${uiPort > 9999 ? 36 : 38}" font-weight="700" fill="#f2f4f7">${uiPort}</text>`
    + '<text x="12" y="110" font-size="15" font-weight="500" fill="#c3cad6">Port</text></g></svg>';
  return `data:image/svg+xml;base64,${Buffer.from(svg).toString('base64')}`;
}
function updateSettingsKeys() {
  if (!server) return; // Port steht noch nicht fest, start() holt es nach
  const image = keyImage();
  for (const context of settingsKeys) {
    send({ event: 'setTitle', context, payload: { title: '', target: 0 } }); // frühere Versionen schrieben den Port in den Titel
    send({ event: 'setImage', context, payload: { image, target: 0 } });
  }
}
function onSettingsAction(e) {
  switch (e.event) {
    case 'willAppear': settingsKeys.add(e.context); updateSettingsKeys(); break;
    case 'willDisappear': settingsKeys.delete(e.context); break;
    case 'keyUp': send({ event: 'openUrl', payload: { url: uiUrl() } }); break; // Taste öffnet die Oberfläche
    case 'propertyInspectorDidAppear': toPI(e.context, piState()); break;
    case 'sendToPlugin': {
      const p = e.payload || {};
      if (p.type === 'getState') toPI(e.context, piState());
      else if (p.type === 'setPort') {
        changePort(Number(p.port)).then(
          () => toPI(e.context, piState({ ok: true })),
          (err) => toPI(e.context, piState({ ok: false, error: err.message, code: err.code, wanted: Number(p.port) })));
      }
      break;
    }
  }
}

function connectOpenDeck() {
  const port = Number(arg('port'));
  ws = new WsClient('127.0.0.1', port);
  ws.on('open', () => {
    send({ event: arg('registerEvent') || 'registerPlugin', uuid: arg('pluginUUID') });
    connected = true;
    // Erst mit der Antwort (didReceiveGlobalSettings) stehen Port und Geräte fest. Bei einer unlesbaren
    // Einstellungsdatei antwortet OpenDeck nicht, dann startet das Plugin ohne den gespeicherten Stand.
    let started = false;
    const once = (stored) => { if (!started) { started = true; clearTimeout(timer); start(stored); } };
    const timer = setTimeout(() => { console.error('OpenDeck did not return the saved settings'); once(null); }, 10000);
    onGlobalSettings = once;
    send({ event: 'getGlobalSettings', context: arg('pluginUUID') });
  });
  ws.on('message', onOpenDeckMessage);
  ws.on('error', (e) => { console.error('OpenDeck connection:', e.message); });
  ws.on('close', () => process.exit(0)); // OpenDeck startet das Plugin bei Bedarf neu
}

// ---- Eingaben aus dem Browser -> OpenDeck ----
function handleInput(i) {
  const d = devices.get(i.device);
  const m = d && MODELS[d.model];
  if (!m || !Number.isInteger(i.position)) return false;
  const keys = m.rows * m.cols;
  switch (i.type) {
    case 'keyDown': case 'keyUp':
      if (i.position < 0 || i.position >= keys) return false;
      send({ event: i.type, payload: { device: d.id, position: i.position } });
      return true;
    case 'encoderDown': case 'encoderUp':
      if (i.position < 0 || i.position >= m.encoders) return false;
      send({ event: i.type, payload: { device: d.id, position: i.position } });
      return true;
    case 'encoderChange':
      if (i.position < 0 || i.position >= m.encoders || !Number.isInteger(i.ticks) || !i.ticks) return false;
      send({ event: 'encoderChange', payload: { device: d.id, position: i.position, ticks: i.ticks } });
      return true;
  }
  return false;
}

// ---- HTTP / SSE ----
const clients = new Set();
function broadcast(type, data) {
  const msg = `event: ${type}\ndata: ${JSON.stringify(data)}\n\n`;
  for (const c of clients) c.write(msg);
}
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml' };

function readJson(req) {
  return new Promise((resolve) => {
    let b = ''; req.on('data', (c) => { b += c; if (b.length > 1e6) req.destroy(); });
    req.on('end', () => { try { resolve(JSON.parse(b || '{}')); } catch { resolve(null); } });
  });
}
const json = (res, code, obj) => { res.writeHead(code, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(obj)); };

async function handleRequest(req, res) {
  // Nur lokale Zugriffe zulassen (DNS-Rebinding-Schutz)
  if (!/^(127\.0\.0\.1|localhost)(:\d+)?$/.test(req.headers.host || '')) { res.writeHead(403); return res.end(); }
  const url = new URL(req.url, 'http://x');
  if (req.method === 'GET' && url.pathname === '/api/state') return json(res, 200, state());
  if (req.method === 'GET' && url.pathname === '/api/events') {
    res.writeHead(200, { 'Content-Type': 'text/event-stream', 'Cache-Control': 'no-cache', Connection: 'keep-alive' });
    res.write(`event: state\ndata: ${JSON.stringify(state())}\n\n`);
    clients.add(res); req.on('close', () => clients.delete(res));
    return;
  }
  if (req.method === 'POST') {
    if (req.headers['content-type'] !== 'application/json') return json(res, 415, { error: 'expected JSON' });
    const body = await readJson(req);
    if (!body) return json(res, 400, { error: 'invalid JSON' });
    if (url.pathname === '/api/input') return json(res, handleInput(body) ? 200 : 400, { ok: true });
    if (url.pathname === '/api/devices/add') {
      if (!MODELS[body.model]) return json(res, 400, { error: 'unknown model' });
      addDevice(body.model); broadcast('state', state()); return json(res, 200, { ok: true });
    }
    if (url.pathname === '/api/devices/remove') {
      const ok = removeDevice(body.id); broadcast('state', state()); return json(res, ok ? 200 : 404, { ok });
    }
  }
  if (req.method === 'GET') {
    const rel = url.pathname === '/' ? 'index.html' : path.normalize(url.pathname).replace(/^(\.\.[/\\])+/, '');
    const file = path.join(UI_DIR, rel);
    if (file.startsWith(UI_DIR + path.sep) && fs.existsSync(file) && fs.statSync(file).isFile()) {
      res.writeHead(200, { 'Content-Type': MIME[path.extname(file)] || 'application/octet-stream' });
      return fs.createReadStream(file).pipe(res);
    }
  }
  res.writeHead(404); res.end();
}

let server = null;
/** Startet einen HTTP-Server auf genau diesem Port (127.0.0.1). */
function bind(port) {
  return new Promise((resolve, reject) => {
    const s = http.createServer(handleRequest);
    s.once('error', reject);
    s.listen(port, '127.0.0.1', () => { s.removeListener('error', reject); resolve(s); });
  });
}
async function listen(port) {
  for (let tries = 0; ; tries++) {
    try { server = await bind(port); break; } catch (e) {
      if (e.code === 'EADDRINUSE' && tries < 10) { port++; continue; }
      console.error(e); process.exit(1);
    }
  }
  uiPort = port;
  console.log(`VirtualOpenDeck UI: ${uiUrl()}`);
}

/** Wechselt die Weboberfläche auf einen neuen Port und speichert ihn. */
async function changePort(port) {
  if (!server) throw new Error('The plugin is still starting');
  if (!validPort(port)) throw Object.assign(new Error('The port must be between 1024 and 65535'), { code: 'invalid' });
  if (port !== uiPort) {
    let next;
    try { next = await bind(port); } catch (e) {
      throw e.code === 'EADDRINUSE' ? Object.assign(new Error(`Port ${port} is already in use`), { code: 'busy' }) : e;
    }
    const old = server;
    server = next; uiPort = port;
    // offene Browser-Tabs auf die neue Adresse umleiten, dann alten Server schließen
    broadcast('moved', { url: uiUrl() });
    for (const c of clients) c.end();
    clients.clear();
    old.close(); old.closeAllConnections?.();
    console.log(`VirtualOpenDeck UI: ${uiUrl()}`);
  }
  settings.port = port; save();
  updateSettingsKeys();
}

if (standalone) start(null); else connectOpenDeck();
