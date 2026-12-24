// Zeichnet die Tasten und Display-Felder der Plugins und macht das Gerät oben auf der Seite bedienbar.
// Alles nur nachgestellt: Die Seite greift weder auf OpenDeck noch auf den Rechner zu.
'use strict';
(() => {
  const de = document.documentElement.lang === 'de';
  const L = (german, english) => (de ? german : english);
  const BG = '#14161b', FG = '#f2f4f7', LAB = '#c3cad6', MUT = '#98a2b3', TRK = '#344054', ACC = '#84adff', OFFBAR = '#667085';
  const OK = '#32d583', MID = '#fdb022', BAD = '#f97066';
  const MUTED = L('Stumm', 'Muted'), VOLUME = L('Lautstärke', 'Volume');
  // Symbole im 24er-Raster, wie in den Plugins
  const I = {
    cpu: '<rect x="5" y="5" width="14" height="14" rx="2"/><rect x="9.5" y="9.5" width="5" height="5"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/>',
    ram: '<path d="M2 7h20v10H2zM6 17v3M10 17v3M14 17v3M18 17v3M7 10.5v3M12 10.5v3M17 10.5v3"/>',
    gpu: '<path d="M2 4v17M2 7h20v10H2M6 17v3h6v-3"/><circle cx="14.5" cy="12" r="2.5"/>',
    clock: '<circle cx="12" cy="12" r="9.5"/><path d="M12 6.5V12l3.5 2"/>',
    power: '<path d="M8 2v5M16 2v5M5 7h14v4a7 7 0 0 1-14 0zM12 18v4"/>',
    auto: '<path d="M4 11a8 8 0 0 1 14-5l2 2M20 3v5h-5M20 13a8 8 0 0 1-14 5l-2-2M4 21v-5h5"/>',
    mouse: '<rect x="6" y="2" width="12" height="20" rx="6"/><path d="M12 6v4"/>',
    headset: '<path d="M3.5 15v-3a8.5 8.5 0 0 1 17 0v3"/><rect x="2" y="13" width="4.5" height="7" rx="2"/><rect x="17.5" y="13" width="4.5" height="7" rx="2"/><path d="M20 20c0 2-2.5 2.5-6 2.5"/>',
    keyboard: '<rect x="1.5" y="5.5" width="21" height="13" rx="2.5"/><path d="M5.5 9.5h.01M9 9.5h.01M12.5 9.5h.01M16 9.5h.01M19 9.5h.01M8 14.5h8"/>',
    gamepad: '<path d="M7.5 6h9c3.5 0 5 3.5 5.5 8 .5 4-3 5.5-5 2.5L15.5 14.5h-7L7 16.5c-2 3-5.5 1.5-5-2.5.5-4.5 2-8 5.5-8z"/><path d="M8 8.5v3.5M6.2 10.2h3.6M15.5 9h.01M17.5 11.5h.01"/>',
    speaker: '<path d="M3.5 9.5H7l5-4v13l-5-4H3.5z"/><path d="M15.5 9.5a3.6 3.6 0 0 1 0 5M18.3 6.8a7.4 7.4 0 0 1 0 10.4"/>',
    mute: '<path d="M3.5 9.5H7l5-4v13l-5-4H3.5zM16 9.5l5 5M21 9.5l-5 5"/>',
    volup: '<path d="M2.5 9.5H6l5-4v13l-5-4H2.5zM15 12h7M18.5 8.5v7"/>',
    voldown: '<path d="M2.5 9.5H6l5-4v13l-5-4H2.5zM15 12h7"/>',
    deck: '<rect x="2" y="3" width="20" height="18" rx="3"/><path d="M7 8h.01M12 8h.01M17 8h.01" stroke-width="3.2"/><circle cx="8" cy="15.3" r="2.2"/><circle cx="16" cy="15.3" r="2.2"/>',
    next: '<path d="M4.5 4.5v15l11.5-7.5zM19.5 4.5v15"/>',
    mic: '<rect x="8.5" y="2" width="7" height="12" rx="3.5"/><path d="M5 11a7 7 0 0 0 14 0M12 18v4M8.5 22h7"/>',
    camera: '<path d="M2.5 18V8.5a2 2 0 0 1 2-2H7L9 3.5h6l2 3h2.5a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2z"/><circle cx="12" cy="13" r="4"/>',
    check: '<circle cx="12" cy="12" r="9.5"/><path d="M7.5 12.5l3 3 6-6.5"/>',
  };
  I.micoff = I.mic + '<path d="M3 3l18 18"/>';
  // Schmale Symbole nach links rücken, damit sie bündig mit dem Text stehen
  const OFF = { mouse: 5, power: 3.5, mic: 4, micoff: 2, next: 3.5 };

  const icon = (n, x, y, s, c) => `<g transform="translate(${x - (OFF[n] || 0) * s / 24} ${y}) scale(${s / 24})" fill="none" stroke="${c}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${I[n]}</g>`;
  const text = (x, y, s, w, c, v, a = 'start') => `<text x="${x}" y="${y}" font-size="${s}" font-weight="${w}" fill="${c}" text-anchor="${a}">${v}</text>`;
  const bar = (x, y, w, h, p, c) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${h / 2}" fill="${TRK}"/>`
    + (p > 0 ? `<rect x="${x}" y="${y}" width="${Math.max(w * p / 100, h)}" height="${h}" rx="${h / 2}" fill="${c}"/>` : '');
  const dots = (cx, y, i, n) => Array.from({ length: n }, (_, k) => `<circle cx="${cx - (n - 1) * 6 + k * 12}" cy="${y}" r="${k === i ? 3.5 : 2.5}" fill="${k === i ? FG : OFFBAR}"/>`).join('');
  const svg = (w, h, body) => `<svg viewBox="0 0 ${w} ${h}" aria-hidden="true"><rect width="${w}" height="${h}" fill="${BG}"/>${body}</svg>`;

  // Display-Feld über einem Drehregler (200 × 100)
  const dial = ({ ic, label, val, col = FG, p, pc, detail, right, dot, big }) => svg(200, 100,
    icon(ic, 10, 8, 22, ACC) + text(38, 24, 14, 600, LAB, label)
    + (right ? icon(right, 172, 10, 18, right === 'mute' ? MUT : ACC) : '')
    + text(10, big ? 68 : 61, big ? 34 : 26, 700, col, val)
    + (detail ? text(190, 60, 12, 500, LAB, detail, 'end') : '')
    + (p === undefined ? '' : bar(10, 72, 180, 8, p, pc || col))
    + (dot ? dots(100, 90, ...dot) : ''));
  // Taste mit Wert (144 × 144)
  const key = ({ ic, name, val, col = FG, icol = ACC, p, pc, dot }) => svg(144, 144,
    icon(ic, 12, 12, 34, icol) + text(12, 86, val.length > 4 ? 32 : 38, 700, col, val)
    + (p === undefined ? '' : bar(12, 97, 120, 9, p, pc || col))
    + text(12, p === undefined ? 110 : 124, 15, 500, LAB, name)
    + (dot ? dots(72, 136, ...dot) : ''));
  // Taste mit großem Symbol
  const face = ({ ic, raw, label, sub, led, col = ACC }) => svg(144, 144,
    (raw || icon(ic, 12, 16, 52, col)) + text(12, sub ? 103 : 114, label.length > 10 ? 19 : 21, 700, FG, label)
    + (led ? `<circle cx="17" cy="121" r="5" fill="${led}"/>` : '')
    + (sub ? text(led ? 28 : 12, 126, 15, 500, LAB, sub) : ''));
  const cover = ([title, artist, sky, sun], paused) => svg(144, 144,
    `<rect width="144" height="144" fill="${sky}"/><circle cx="94" cy="50" r="30" fill="${sun}"/><path d="M0 92L42 52l34 34 22-20 46 40v38H0z" fill="#3e4fa8"/><path d="M0 112l50-24 40 20 54-22v58H0z" fill="#131a3d"/>`
    + (paused ? `<rect width="144" height="144" fill="${BG}" opacity=".6"/><path d="M56 24v48l40-24z" fill="#fff" stroke="#fff" stroke-width="5" stroke-linejoin="round"/>` : '')
    + `<rect y="92" width="144" height="52" fill="${BG}" opacity=".9"/>` + text(10, 114, 17, 700, FG, title) + text(10, 133, 14, 500, LAB, artist));
  const CALC = '<rect x="12" y="14" width="54" height="54" rx="12" fill="#175cd3"/><rect x="22" y="23" width="34" height="11" rx="3" fill="#fff"/>'
    + [0, 1].map((r) => [0, 1, 2].map((c) => `<rect x="${22 + c * 12.5}" y="${40 + r * 10}" width="9" height="7" rx="2" fill="#b2ccff"/>`).join('')).join('');

  // Beispiele fuer HopKey, eigene Zeichnungen statt echter Logos
  const tile = (color, body) => `<rect x="12" y="14" width="72" height="72" rx="14" fill="${color}"/>${body}`;
  const SMILE = '<circle cx="48" cy="50" r="36" fill="#ffcc4d"/><g fill="#664500"><ellipse cx="36" cy="43" rx="4.5" ry="6.5"/><ellipse cx="60" cy="43" rx="4.5" ry="6.5"/></g><path d="M31 58c4 9 11 12 17 12s13-3 17-12" fill="none" stroke="#664500" stroke-width="5" stroke-linecap="round"/>';
  const cut = (raw, label) => svg(144, 144, raw + text(12, 119, 21, 700, FG, label));

  // Beispiele fuer VoiceDial mit erfundenen Personen
  const person = ({ color, name, sub, talk, chosen, muted }) => svg(144, 144,
    `<g opacity="${muted ? 0.38 : 1}"><circle cx="48" cy="48" r="34" fill="${color}"/><g fill="#fff"><circle cx="48" cy="40" r="11"/><path d="M27 70c2-12 10-17 21-17s19 5 21 17a34 34 0 0 1-42 0z"/></g></g>`
    + (talk ? `<circle cx="48" cy="48" r="38.5" fill="none" stroke="${OK}" stroke-width="4.5"/>` : '')
    + text(12, 109, 21, 700, muted ? MUT : FG, name) + text(12, 130, 16, 500, muted ? BAD : LAB, sub)
    + (muted ? `<circle cx="112" cy="30" r="19" fill="#262a33"/>${icon('mute', 101, 19, 22, BAD)}` : '')
    + (chosen ? `<rect x="3" y="3" width="138" height="138" rx="9" fill="none" stroke="${ACC}" stroke-width="6"/>` : ''));

  const load = (p) => (p <= 60 ? OK : p <= 85 ? MID : BAD);
  const charge = (p) => (p <= 20 ? BAD : p <= 50 ? MID : OK);
  const BATTERY = [['mouse', 'MX Master 3S', 15], ['keyboard', 'Keychron K3', 42], ['headset', 'WH-1000XM5', 88], ['gamepad', 'DualSense', 100]];
  const SONGS = [[L('Nachtfahrt', 'Night Drive'), L('Polarkreis', 'Arctic Circle'), '#1f2a5a', '#fdb022'], [L('Morgenrot', 'Red Dawn'), L('Polarkreis', 'Arctic Circle'), '#7a2e4a', '#ffd27a'], [L('Mondsee', 'Moon Lake'), L('Polarkreis', 'Arctic Circle'), '#12343b', '#e4edff']];

  const battery = (i, dotted = true) => { const [ic, name, p] = BATTERY[i]; return key({ ic, name, val: `${p}%`, col: charge(p), p, dot: dotted && [i, BATTERY.length] }); };
  const volume = (ic, label, v, muted) => dial({ ic, label, val: muted ? MUTED : `${v}%`, col: muted ? MUT : FG, p: v, pc: muted ? OFFBAR : ACC, right: ic === 'gamepad' && (muted ? 'mute' : 'speaker') });
  const page = (i, auto) => {
    const now = new Date(), two = (n) => String(n).padStart(2, '0');
    const more = { dot: [i, 5], right: auto && 'auto' };
    const usage = (ic, label, p, detail) => dial({ ic, label, val: `${p}%`, col: load(p), p, detail, ...more });
    return [
      () => usage('cpu', 'CPU', 23), () => usage('ram', 'RAM', 71, L('22,7 / 32 GB', '22.7 / 32 GB')), () => usage('gpu', 'GPU', 96),
      () => dial({ ic: 'clock', label: de ? `${two(now.getDate())}.${two(now.getMonth() + 1)}.${now.getFullYear()}` : `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`, val: `${two(now.getHours())}:${two(now.getMinutes())}`, big: true, ...more }),
      () => dial({ ic: 'power', label: L('PC-Steckdose', 'PC smart plug'), val: '143 W', big: true, ...more }),
    ][i]();
  };
  const mic = (on) => key({ ic: on ? 'mic' : 'micoff', name: L('Mikrofon', 'Microphone'), val: on ? L('An', 'On') : MUTED, col: on ? OK : BAD, icol: on ? OK : BAD });
  const calc = (runs) => face({ raw: CALC, label: L('Rechner', 'Calculator'), sub: runs ? L('Läuft', 'Running') : L('Geschlossen', 'Closed'), led: runs ? OK : OFFBAR });

  // ---------- Bilder bei den Plugins ----------
  const FACES = {
    steam: () => volume('gamepad', 'Portal 2', 65, false), steamMute: () => volume('gamepad', 'Portal 2', 65, true),
    bat0: () => battery(0), bat1: () => battery(1), bat2: () => battery(2),
    page0: () => page(0), page1: () => page(1), page2: () => page(2, true), page4: () => page(4),
    media: () => cover(SONGS[0]), vol: () => key({ ic: 'speaker', name: VOLUME, val: '65%', p: 65, pc: ACC }),
    cut0: () => cut(tile('#e5484d', '<path d="M38 34v32l28-16z" fill="#fff" stroke="#fff" stroke-width="4" stroke-linejoin="round"/>'), 'Videos'),
    cut1: () => cut(tile('#12a594', '<path d="M27 51l21-20 21 20M33 47v23h30V47" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>'), L('Zuhause', 'Home')),
    cut2: () => cut(SMILE, L('Bilder', 'Photos')),
    voice0: () => person({ color: '#5b5bd6', name: 'Jonas', sub: '80%', talk: true }),
    voice1: () => person({ color: '#1d7a74', name: 'Lena', sub: '120%', chosen: true }),
    voice2: () => person({ color: '#d9487d', name: 'Mia', sub: MUTED, muted: true }),
    open: () => calc(true), mic: () => mic(false), shot: () => face({ ic: 'camera', label: 'Screenshot', sub: L('Vollbild', 'Full screen') }),
  };
  for (const el of document.querySelectorAll('[data-face]')) el.innerHTML = FACES[el.dataset.face]();

  // Verlinkte Abschnitte, die zugeklappt sind, beim Anspringen öffnen
  const openTarget = () => { const t = location.hash && document.getElementById(location.hash.slice(1)); if (t && t.tagName === 'DETAILS') t.open = true; };
  addEventListener('hashchange', openTarget);
  openTarget();

  // Beim Wechsel der Sprache an derselben Stelle bleiben
  const other = document.querySelector('.lang');
  other.addEventListener('click', () => { other.hash = location.hash; });

  // ---------- Bedienbares Gerät ----------
  const clamp = (v) => Math.min(100, Math.max(0, v));
  const s = { bat: 2, song: 0, paused: false, calc: true, mic: true, saved: false, vol: 40, volMute: false, game: 65, gameMute: false, info: 0, auto: false, clock: 3, clockAuto: false };
  const say = document.querySelector('.say');
  let timer, saved;
  const runAuto = () => {
    clearInterval(timer);
    if (s.auto || s.clockAuto) timer = setInterval(() => {
      if (s.auto) s.info = (s.info + 1) % 5;
      if (s.clockAuto) s.clock = (s.clock + 1) % 5;
      draw();
    }, 3000);
  };
  const setVol = (d) => { s.vol = clamp(s.vol + d); if (d > 0) s.volMute = false; };
  const volText = () => L(`SwissDeck: Lautstärke ${s.volMute ? 'stumm' : `${s.vol} %`}.`, `SwissDeck: volume ${s.volMute ? 'muted' : `${s.vol}%`}.`);

  const KEYS = [
    [L('Bluetooth-Akku, nächstes Gerät', 'Bluetooth battery, next device'), () => battery(s.bat), () => { s.bat = (s.bat + 1) % 4; return L(`JuiceBox: ${BATTERY[s.bat][1]} hat noch ${BATTERY[s.bat][2]} %.`, `JuiceBox: ${BATTERY[s.bat][1]} is at ${BATTERY[s.bat][2]}%.`); }],
    [L('Wiedergabe starten oder pausieren', 'Play or pause'), () => cover(SONGS[s.song], s.paused), () => { s.paused = !s.paused; return L(`SwissDeck: Wiedergabe ${s.paused ? 'pausiert' : 'läuft'}.`, `SwissDeck: ${s.paused ? 'paused' : 'playing'}.`); }],
    [L('Nächster Titel', 'Next track'), () => face({ ic: 'next', label: L('Vor', 'Next') }), () => { s.song = (s.song + 1) % 3; s.paused = false; return L(`SwissDeck: Jetzt läuft „${SONGS[s.song][0]}“.`, `SwissDeck: now playing “${SONGS[s.song][0]}”.`); }],
    [L('Rechner öffnen oder schließen', 'Open or close the calculator'), () => calc(s.calc), () => { s.calc = !s.calc; return L(`SwissDeck: Rechner ${s.calc ? 'geöffnet' : 'geschlossen'}.`, `SwissDeck: calculator ${s.calc ? 'opened' : 'closed'}.`); }],
    [L('Mikrofon umschalten', 'Toggle microphone'), () => mic(s.mic), () => { s.mic = !s.mic; return L(`SwissDeck: Mikrofon ${s.mic ? 'an' : 'stumm'}.`, `SwissDeck: microphone ${s.mic ? 'on' : 'muted'}.`); }],
    [L('Screenshot aufnehmen', 'Take a screenshot'), () => (s.saved ? face({ ic: 'check', label: L('Gespeichert', 'Saved'), col: OK }) : FACES.shot()), () => { s.saved = true; clearTimeout(saved); saved = setTimeout(() => { s.saved = false; draw(); }, 1500); return L('SwissDeck: Screenshot gespeichert (hier natürlich nur gespielt).', 'SwissDeck: screenshot saved (just pretending here, of course).'); }],
    [L('Leiser', 'Volume down'), () => key({ ic: 'voldown', name: VOLUME, val: `${s.vol}%`, p: s.vol, pc: ACC }), () => { setVol(-5); return volText(); }],
    [L('Lauter', 'Volume up'), () => key({ ic: 'volup', name: VOLUME, val: `${s.vol}%`, p: s.vol, pc: ACC }), () => { setVol(5); return volText(); }],
    [L('Ton stumm schalten', 'Mute'), () => key({ ic: 'mute', name: VOLUME, val: s.volMute ? MUTED : `${s.vol}%`, col: s.volMute ? MUT : FG, icol: s.volMute ? MUT : ACC, p: s.vol, pc: s.volMute ? OFFBAR : ACC }), () => { s.volMute = !s.volMute; return volText(); }],
    [L('Port der Weboberfläche', 'Port of the web interface'), () => key({ ic: 'deck', name: 'Port', val: '8765' }), () => L('GhostDeck: Diese Taste öffnet die Weboberfläche und zeigt ihren Port.', 'GhostDeck: this key opens the web interface and shows its port.')],
  ];
  const infoKnob = (name, pos, auto) => [name, () => page(s[pos], s[auto]),
    (d) => { s[pos] = (s[pos] + d + 5) % 5; s[auto] = false; runAuto(); return L('GlanceDial: Drehen wechselt die Seite.', 'GlanceDial: turning changes the page.'); },
    () => { s[auto] = !s[auto]; runAuto(); return s[auto] ? L('GlanceDial: Die Seiten wechseln jetzt von selbst.', 'GlanceDial: the pages now switch by themselves.') : L('GlanceDial: Der automatische Wechsel ist aus.', 'GlanceDial: automatic switching is off.'); }];
  const KNOBS = [
    [L('Spiel-Lautstärke', 'Game volume'), () => volume('gamepad', 'Portal 2', s.game, s.gameMute),
      (d) => { s.game = clamp(s.game + d * 5); if (d > 0) s.gameMute = false; return L(`GameFader: Portal 2 steht auf ${s.game} %.`, `GameFader: Portal 2 is at ${s.game}%.`); },
      () => { s.gameMute = !s.gameMute; return L(`GameFader: Portal 2 ist ${s.gameMute ? 'stumm' : 'wieder zu hören'}.`, `GameFader: Portal 2 is ${s.gameMute ? 'muted' : 'no longer muted'}.`); }],
    infoKnob(L('Info-Seiten', 'Info pages'), 'info', 'auto'),
    [L('Gesamtlautstärke', 'System volume'), () => volume('speaker', VOLUME, s.vol, s.volMute), (d) => { setVol(d * 5); return volText(); }, () => { s.volMute = !s.volMute; return volText(); }],
    infoKnob(L('Uhr und weitere Info-Seiten', 'Clock and more info pages'), 'clock', 'clockAuto'),
  ];

  const make = (parent, tag, props = {}) => parent.appendChild(Object.assign(document.createElement(tag), props));
  const deck = document.querySelector('.deck');
  const rows = ['keys', 'strip', 'knobs'].map((className) => make(deck, 'div', { className }));
  const act = (msg) => { say.textContent = msg; draw(); };
  const keyEls = KEYS.map(([title, , press]) => {
    const b = make(rows[0], 'button', { type: 'button', title });
    b.setAttribute('aria-label', title);
    b.addEventListener('click', () => act(press()));
    return b;
  });
  const dialEls = KNOBS.map(() => make(rows[1], 'div'));
  KNOBS.forEach(([name, , turn, press], n) => {
    const cell = make(rows[2], 'div');
    let angle = [40, -30, 10, 0][n], drag = null;
    const step = (label, d) => {
      const b = make(cell, 'button', { type: 'button', className: 'step', textContent: d < 0 ? '‹' : '›' });
      b.setAttribute('aria-label', `${name}: ${label}`);
      b.addEventListener('click', () => rotate(d));
    };
    step(L('nach links drehen', 'turn left'), -1);
    const knob = make(cell, 'button', { type: 'button', className: 'knob' });
    knob.setAttribute('aria-label', `${name}: ${L('Regler drücken, mit den Pfeiltasten drehen', 'press the dial, turn it with the arrow keys')}`);
    const ring = make(knob, 'i');
    step(L('nach rechts drehen', 'turn right'), 1);
    const show = () => { ring.style.transform = `rotate(${angle}deg)`; };
    const rotate = (d) => { angle += d * 24; show(); act(turn(d)); };
    show();
    const at = (e) => { const r = knob.getBoundingClientRect(); return Math.atan2(e.clientY - r.top - r.height / 2, e.clientX - r.left - r.width / 2) * 180 / Math.PI; };
    knob.addEventListener('pointerdown', (e) => { knob.setPointerCapture(e.pointerId); drag = { last: at(e), sum: 0, moved: false }; });
    knob.addEventListener('pointermove', (e) => {
      if (!drag) return;
      const a = at(e);
      drag.sum += ((a - drag.last + 540) % 360) - 180;
      drag.last = a;
      while (Math.abs(drag.sum) >= 24) { const d = Math.sign(drag.sum); drag.sum -= d * 24; drag.moved = true; rotate(d); }
    });
    // Nach dem Ziehen folgt noch ein Klick, der nicht als Drücken zählt
    let skip = false;
    const end = () => { skip = !!drag && drag.moved; drag = null; };
    knob.addEventListener('pointerup', end);
    knob.addEventListener('pointercancel', () => { drag = null; });
    knob.addEventListener('click', () => { if (skip) { skip = false; return; } act(press()); });
    knob.addEventListener('keydown', (e) => {
      const d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key];
      if (d) { e.preventDefault(); rotate(d); }
    });
  });
  function draw() {
    KEYS.forEach(([, paint], i) => { keyEls[i].innerHTML = paint(); });
    KNOBS.forEach(([, paint], i) => { dialEls[i].innerHTML = paint(); });
  }
  draw();
  setInterval(draw, 20000); // Uhrzeit
})();
