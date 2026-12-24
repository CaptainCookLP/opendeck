'use strict';
// Mock-OpenDeck: prüft Registrierung, Eingaben (Browser -> OpenDeck) und setImage/setBrightness (OpenDeck -> UI).
const { WebSocketServer } = require('ws');
const { spawn } = require('child_process');
const path = require('path');
const os = require('os');
const fs = require('fs');
const assert = require('assert');

// Ordner wie bei OpenDeck: plugins/<Plugin>/, profiles/<Geräte-ID>/, settings/ (hier nur im Speicher: globals)
const ROOT = fs.mkdtempSync(path.join(os.tmpdir(), 'vod-'));
const UUID = 'io.github.captaincooklp.ghostdeck.sdPlugin';
const PLUGIN = path.join(ROOT, 'plugins', UUID);
/** Wie OpenDeck beim Installieren: Plugin-Ordner komplett ersetzen. */
const install = () => {
  fs.rmSync(PLUGIN, { recursive: true, force: true });
  fs.cpSync(path.join(__dirname, '..', UUID), PLUGIN, { recursive: true, filter: (f) => !/(devices|settings)\.json/.test(path.basename(f)) });
};
let globals = null; // globale Einstellungen des Plugins, null = noch nie gespeichert

const WS_PORT = 28921, UI_PORT = 28931, UI_PORT2 = 28941, UI_PORT2_BUSY = 28951;
const wss = new WebSocketServer({ port: WS_PORT, host: '127.0.0.1' });
const inbox = [];
let sock;
wss.on('connection', (s) => { sock = s; s.on('message', (raw) => {
  const m = JSON.parse(raw.toString());
  if (m.event === 'getGlobalSettings' && m.context === UUID) s.send(JSON.stringify({ event: 'didReceiveGlobalSettings', payload: { settings: globals || {} } }));
  else if (m.event === 'setGlobalSettings' && m.context === UUID) globals = m.payload;
  else inbox.push(m);
}); });

let plugin;
const start = () => { plugin = spawn('node', ['plugin.js', '-port', WS_PORT, '-pluginUUID', UUID, '-registerEvent', 'registerPlugin', '-info', '{}'],
  { cwd: PLUGIN, env: { ...process.env, VIRTUAL_DECK_PORT: UI_PORT }, stdio: 'inherit' }); };
const stop = async () => { const gone = new Promise((r) => plugin.once('exit', r)); plugin.kill(); await gone; inbox.length = 0; };

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const api = (p, b) => fetch(`http://127.0.0.1:${UI_PORT}${p}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(b) });
const waitFor = async (f) => { for (let i = 0; i < 50; i++) { const r = f(); if (r) return r; await sleep(100); } throw new Error('Timeout'); };

(async () => {
  try {
    install(); start();
    const reg = await waitFor(() => inbox.find((m) => m.event === 'registerPlugin'));
    assert.equal(reg.uuid, UUID);
    await waitFor(() => inbox.find((m) => m.event === 'openUrl')); // UI-URL wird beim ersten Start geöffnet

    const expect = { akp03: [3, 3, 3], akp03e: [3, 3, 3], akp03r: [3, 3, 3], akp05: [2, 5, 4], akp05e: [2, 5, 4], akp05epro: [2, 5, 4],
      akp153: [3, 6, 0], akp153e: [3, 6, 0], akp153r: [3, 6, 0] };
    for (const m of Object.keys(expect)) await api('/api/devices/add', { model: m });
    await waitFor(() => inbox.filter((m) => m.event === 'registerDevice').length === 9);
    for (const r of inbox.filter((m) => m.event === 'registerDevice')) {
      const model = r.payload.id.split('-')[1];
      assert(r.payload.id.startsWith('vd'));
      assert.deepEqual([r.payload.rows, r.payload.columns, r.payload.encoders], expect[model], model);
      assert.equal(r.payload.type, model.startsWith('akp05') ? 7 : 0, model);
    }
    const a05 = inbox.find((m) => m.event === 'registerDevice' && m.payload.id.includes('akp05-')).payload.id;

    inbox.length = 0;
    await api('/api/input', { device: a05, type: 'keyDown', position: 9 });
    await api('/api/input', { device: a05, type: 'keyUp', position: 9 });
    await api('/api/input', { device: a05, type: 'encoderChange', position: 3, ticks: -1 });
    await api('/api/input', { device: a05, type: 'encoderDown', position: 0 });
    await waitFor(() => inbox.length === 4);
    assert.deepEqual(inbox[0], { event: 'keyDown', payload: { device: a05, position: 9 } });
    assert.deepEqual(inbox[2], { event: 'encoderChange', payload: { device: a05, position: 3, ticks: -1 } });
    assert.equal((await api('/api/input', { device: a05, type: 'keyDown', position: 10 })).status, 400); // außerhalb
    assert.equal((await api('/api/input', { device: a05, type: 'encoderChange', position: 4, ticks: 1 })).status, 400);

    sock.send(JSON.stringify({ event: 'setImage', device: a05, controller: 'Keypad', position: 2, image: 'data:image/png;base64,AAAA' }));
    sock.send(JSON.stringify({ event: 'setImage', device: a05, controller: 'Encoder', position: 1, image: 'data:image/png;base64,BBBB' }));
    sock.send(JSON.stringify({ event: 'setBrightness', device: a05, brightness: 40 }));
    await sleep(200);
    const state = await (await fetch(`http://127.0.0.1:${UI_PORT}/api/state`)).json();
    const d = state.devices.find((x) => x.id === a05);
    assert.equal(d.images[2], 'data:image/png;base64,AAAA'); assert.equal(d.brightness, 40);
    assert.equal(d.encImages[1], 'data:image/png;base64,BBBB'); assert.equal(d.images[1], undefined);
    sock.send(JSON.stringify({ event: 'setImage', device: a05, position: null, image: null }));
    await sleep(200);
    assert.deepEqual((await (await fetch(`http://127.0.0.1:${UI_PORT}/api/state`)).json()).devices.find((x) => x.id === a05).encImages, {});

    inbox.length = 0;
    await api('/api/devices/remove', { id: a05 });
    await waitFor(() => inbox.find((m) => m.event === 'deregisterDevice' && m.payload === a05));
    await waitFor(() => globals?.devices.length === 8);

    // Einstellungs-Taste: Bild zeigt den Port, Property Inspector ändert ihn
    const ACTION = 'io.github.captaincooklp.ghostdeck.settings', ctx = 'ctx-settings';
    const ev = (event, payload) => sock.send(JSON.stringify({ event, action: ACTION, context: ctx, device: 'x', payload }));
    const toPI = () => waitFor(() => { const i = inbox.findIndex((m) => m.event === 'sendToPropertyInspector'); return i >= 0 && inbox.splice(i, 1)[0]; });
    inbox.length = 0;
    ev('willAppear', { settings: {} });
    const keySvg = () => {
      const m = inbox.find((x) => x.event === 'setImage' && x.context === ctx);
      return m && Buffer.from(m.payload.image.replace('data:image/svg+xml;base64,', ''), 'base64').toString();
    };
    assert((await waitFor(keySvg)).includes(`>${UI_PORT}</text>`));
    assert.equal(inbox.find((m) => m.event === 'setTitle').payload.title, ''); // alter Titel wird geleert
    ev('sendToPlugin', { type: 'getState' });
    assert.equal((await toPI()).payload.port, UI_PORT);

    ev('sendToPlugin', { type: 'setPort', port: 80 });
    assert.equal((await toPI()).payload.ok, false); // ungültig

    const blocker = require('net').createServer().listen(UI_PORT2_BUSY, '127.0.0.1');
    await sleep(100);
    ev('sendToPlugin', { type: 'setPort', port: UI_PORT2_BUSY });
    const busy = (await toPI()).payload;
    assert.equal(busy.ok, false); assert.equal(busy.code, 'busy'); assert.equal(busy.wanted, UI_PORT2_BUSY); assert.equal(busy.port, UI_PORT);
    blocker.close();

    const es = await fetch(`http://127.0.0.1:${UI_PORT}/api/events`); // offener Browser-Tab
    const reader = es.body.getReader();
    inbox.length = 0;
    ev('sendToPlugin', { type: 'setPort', port: UI_PORT2 });
    const moved = (await toPI()).payload;
    assert.equal(moved.ok, true); assert.equal(moved.port, UI_PORT2); assert.equal(moved.saved, UI_PORT2);
    let sse = ''; for (let r; !(r = await reader.read()).done;) sse += Buffer.from(r.value).toString();
    assert.match(sse, new RegExp(`event: moved\ndata: \\{"url":"http://127.0.0.1:${UI_PORT2}/"\\}`));
    assert(keySvg().includes(`>${UI_PORT2}</text>`));
    assert.equal((await fetch(`http://127.0.0.1:${UI_PORT2}/api/state`)).status, 200);
    await assert.rejects(fetch(`http://127.0.0.1:${UI_PORT}/api/state`)); // alter Port geschlossen
    assert.equal(globals.port, UI_PORT2);

    inbox.length = 0;
    ev('keyUp', {});
    assert.equal((await waitFor(() => inbox.find((m) => m.event === 'openUrl'))).payload.url, `http://127.0.0.1:${UI_PORT2}/`);

    // Update: OpenDeck ersetzt den Plugin-Ordner, Geräte und Port bleiben
    const registered = async (n) => {
      await waitFor(() => inbox.filter((m) => m.event === 'registerDevice').length >= n);
      await sleep(200);
      return inbox.filter((m) => m.event === 'registerDevice').map((m) => m.payload.id);
    };
    const uiPort = async (p) => assert.equal((await fetch(`http://127.0.0.1:${p}/api/state`)).status, 200);
    const before = globals.devices.map((x) => x.id);
    await stop(); install(); start();
    assert.deepEqual(await registered(8), before);
    await uiPort(UI_PORT2);
    assert(!inbox.some((m) => m.event === 'openUrl')); // Oberfläche öffnet sich nur ohne Geräte
    assert.deepEqual(fs.readdirSync(PLUGIN).filter((f) => /devices|settings\.json/.test(f)), []);

    // Erstes Update von 0.2.0: devices.json ist weg, die Geräte kommen aus den Profilen
    const profiles = path.join(ROOT, 'profiles');
    for (const id of ['vd-akp05epro-2', 'vd-akp03-1', 'vd-unbekannt-3', 'sd-ABC']) fs.mkdirSync(path.join(profiles, id), { recursive: true });
    for (const id of ['vd-akp03-1', 'vd-akp153-4']) fs.writeFileSync(path.join(profiles, id + '.json'), '{}');
    await stop(); globals = null; install(); start();
    assert.deepEqual(await registered(3), ['vd-akp03-1', 'vd-akp05epro-2', 'vd-akp153-4']);
    await waitFor(() => globals?.devices.length === 3);
    await uiPort(UI_PORT);

    // Von Hand zurückgelegte Dateien werden genau einmal übernommen
    await stop();
    fs.writeFileSync(path.join(PLUGIN, 'devices.json'), JSON.stringify([{ id: 'vd-akp03-1', model: 'akp03' }]));
    fs.writeFileSync(path.join(PLUGIN, 'settings.json'), JSON.stringify({ port: UI_PORT2 }));
    start();
    assert.deepEqual(await registered(1), ['vd-akp03-1']);
    await waitFor(() => globals.port === UI_PORT2 && globals.devices.length === 1);
    await uiPort(UI_PORT2);
    await waitFor(() => !fs.existsSync(path.join(PLUGIN, 'devices.json')) && !fs.existsSync(path.join(PLUGIN, 'settings.json')));

    // Alle Geräte entfernt: Die Profile bringen sie nicht zurück
    await stop(); globals = { devices: [] }; start();
    await waitFor(() => inbox.find((m) => m.event === 'openUrl'));
    assert(!inbox.some((m) => m.event === 'registerDevice'));
    console.log('E2E OK');
    process.exitCode = 0;
  } catch (e) { console.error('E2E FEHLER', e); process.exitCode = 1; }
  plugin.kill(); wss.close(); fs.rmSync(ROOT, { recursive: true, force: true }); setTimeout(() => process.exit(process.exitCode), 200);
})();
