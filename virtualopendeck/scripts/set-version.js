'use strict';
// Setzt die Version in manifest.json und package.json: node scripts/set-version.js 1.2.3
const fs = require('fs');
const v = (process.argv[2] || '').replace(/^v/, '');
if (!/^\d+\.\d+\.\d+$/.test(v)) { console.error('Version muss X.Y.Z sein, erhalten: ' + process.argv[2]); process.exit(1); }
for (const f of ['io.github.captaincooklp.ghostdeck.sdPlugin/manifest.json', 'package.json']) {
  const j = JSON.parse(fs.readFileSync(f, 'utf8'));
  if (j.Version !== undefined) j.Version = v; else j.version = v;
  fs.writeFileSync(f, JSON.stringify(j, null, 2) + '\n');
}
console.log('Version gesetzt:', v);
