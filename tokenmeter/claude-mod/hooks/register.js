// TokenMeter: schreibt die Verbrauchswerte jeder Claude-Code-Sitzung nach
// ~/.tokenmeter/sessions/<Sitzung>.json. Das OpenDeck-Plugin liest diese Dateien.
// Es werden nur Zahlen gespeichert, keine Prompts, Antworten oder Pfade.

const SLOT_MS = 15 * 60 * 1000
const KEEP_SLOTS = 48 * 4 // 48 Stunden

let current = null // { id, path, data }
let queue = Promise.resolve()

function emptyData(cost) {
  return { version: 1, updatedAt: 0, lastCost: cost, limits: null, context: null, slots: {} }
}

// Daten der laufenden Sitzung. /clear beginnt eine neue Sitzung, dann wechselt die Datei.
async function load($) {
  const id = await $.session.id()
  if (current && current.id === id) return current
  const home = (await $.env.get('USERPROFILE')) || (await $.env.get('HOME'))
  if (!home) throw new Error('kein Benutzerordner')
  const path = home.replace(/[\\/]+$/, '') + '/.tokenmeter/sessions/' + id.replace(/[^\w-]/g, '_') + '.json'
  let data = null
  try {
    data = JSON.parse(await $.fs.read(path))
  } catch {}
  if (!data || data.version !== 1 || !data.slots) {
    // Läuft die Sitzung schon länger, zählen die bisherigen Kosten nicht als "heute".
    const usage = current ? null : await $.session.usage()
    data = emptyData(usage?.cost?.usd ?? 0)
  }
  current = { id, path, data }
  return current
}

function add(data, now, tokens, usd) {
  const slot = Math.floor(now / SLOT_MS)
  const old = data.slots[slot] ?? [0, 0]
  data.slots[slot] = [old[0] + tokens, old[1] + usd]
  for (const key of Object.keys(data.slots)) {
    if (Number(key) <= slot - KEEP_SLOTS) delete data.slots[key]
  }
}

// Gelesene Cache-Tokens zählen nicht mit, sonst würde jede Anfrage den ganzen Verlauf erneut zählen.
function countTokens(usage) {
  return (usage.input_tokens ?? 0) + (usage.cache_creation_input_tokens ?? 0) + (usage.output_tokens ?? 0)
}

function applyMeasure(data, now, measure) {
  if (measure.rateLimits.length > 0) {
    const limits = { at: now }
    for (const limit of measure.rateLimits) {
      limits[limit.kind] = { percent: limit.percentUsed, resetsAt: limit.resetsAt ?? null }
    }
    data.limits = limits
  }
  if (measure.context.tokens !== undefined) {
    data.context = { tokens: measure.context.tokens, window: measure.context.window }
  }
  if (measure.cost) {
    const usd = measure.cost.usd
    // Kleiner als zuletzt: Die Zählung hat neu begonnen.
    add(data, now, 0, usd >= data.lastCost ? usd - data.lastCost : usd)
    data.lastCost = usd
  }
}

async function store($, change) {
  const session = await load($)
  const now = await $.clock.now()
  if (change.usage) add(session.data, now, countTokens(change.usage), 0)
  if (change.measure) applyMeasure(session.data, now, change.measure)
  session.data.updatedAt = now
  await $.fs.write(session.path, JSON.stringify(session.data))
}

// Nacheinander schreiben. Ein Fehler darf Claude Code nie stören.
function record($, change) {
  queue = queue.then(() => store($, change)).catch(() => {})
  return queue
}

async function prepare($) {
  try {
    await load($)
  } catch {}
}

export function register(on) {
  on('session.start', async ($, e, next) => {
    const result = await next(e)
    await prepare($)
    return result
  })

  // Auch Subagenten: Jeder meldet das Ende seines eigenen Durchlaufs.
  on('turn.complete', async ($, e, next) => {
    const result = await next(e)
    if (e.usage) await record($, { usage: e.usage })
    return result
  })

  on('session.measure', async ($, e, next) => {
    const result = await next(e)
    await record($, { measure: e })
    return result
  })
}
