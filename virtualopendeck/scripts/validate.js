'use strict';
// Prüft Manifest und Plugin-Struktur (läuft in der CI).
const fs = require('fs');
const assert = require('assert');
const dir = 'io.github.captaincooklp.ghostdeck.sdPlugin';
const m = JSON.parse(fs.readFileSync(`${dir}/manifest.json`, 'utf8'));
for (const k of ['Name', 'Author', 'Version', 'Icon', 'CodePath', 'OS', 'Actions', 'DeviceNamespace']) assert(m[k] !== undefined, `manifest: ${k} fehlt`);
assert.equal(m.DeviceNamespace.length, 2, 'DeviceNamespace muss 2 Zeichen lang sein');
assert(/^\d+\.\d+\.\d+$/.test(m.Version), 'Version muss X.Y.Z sein');
assert.equal(m.Version, require('../package.json').version, 'Version in manifest.json und package.json weicht ab');
for (const f of [m.CodePath, m.Icon + '.png', 'ui/index.html', 'ui/app.js']) assert(fs.existsSync(`${dir}/${f}`), `Datei fehlt: ${f}`);
for (const act of m.Actions) {
  assert(act.UUID && act.Name && act.States?.length, `Aktion unvollständig: ${act.UUID}`);
  for (const f of [act.Icon + '.png', act.Icon + '@2x.png', ...act.States.map((st) => st.Image + '.png')]) assert(fs.existsSync(`${dir}/${f}`), `Datei fehlt: ${f}`);
  if (act.PropertyInspectorPath) assert(fs.existsSync(`${dir}/${act.PropertyInspectorPath}`), `Datei fehlt: ${act.PropertyInspectorPath}`);
  assert(fs.readFileSync(`${dir}/plugin.js`, 'utf8').includes(`'${act.UUID}'`), `Aktion ${act.UUID} wird in plugin.js nicht behandelt`);
}
assert(fs.readFileSync(`${dir}/plugin.js`, 'utf8').includes(`'${m.DeviceNamespace}'`), 'Namespace in plugin.js passt nicht zum Manifest');
console.log('Manifest OK, Version', m.Version);
