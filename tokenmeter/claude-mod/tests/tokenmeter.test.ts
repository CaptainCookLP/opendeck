import { expect, mock, test } from 'claude-code/testing'

const NOW = 1_800_000_000_000
const SLOT = String(Math.floor(NOW / 900_000))
const WINDOW = 200_000

function stubs(
  on: any,
  files: Map<string, string>,
  session = { id: 'abc', usd: 0 },
  write = (path: string, text: string) => void files.set(path, text),
) {
  on('session.id', () => ({ value: session.id }))
  on('session.usage', () => ({
    value: { startedAt: 0, context: { window: WINDOW }, rateLimits: [], cost: { usd: session.usd } },
  }))
  on('env.get', ($: any, e: any) => ({ value: e.name === 'HOME' ? '/home/u' : undefined }))
  on('fs.read', ($: any, e: any) => {
    if (!files.has(e.path)) throw new Error('ENOENT')
    return { value: files.get(e.path) }
  })
  on('fs.write', ($: any, e: any) => {
    write(e.path, e.text)
    return { value: undefined }
  })
  on('session.start', () => ({}))
  on('turn.complete', ($: any, e: any) => ({ text: e.answer }))
  on('session.measure', ($: any, e: any) => ({ changed: e.changed }))
}

const usage = (input: number, output: number) => ({
  input_tokens: input,
  output_tokens: output,
  cache_creation_input_tokens: 100,
  cache_read_input_tokens: 999_999,
  model: 'm',
})
const turn = (u?: object, agentId?: string) =>
  ({ answer: 'ok', durationMs: 1, isAborted: false, turnId: 't', reason: 'answer', usage: u, agentId }) as any
const measure = (usd: number, limits: object[] = []) =>
  ({ context: { tokens: 84_000, window: WINDOW, percent: 42 }, rateLimits: limits, cost: { usd }, changed: ['cost'] }) as any
const file = (files: Map<string, string>, id = 'abc') =>
  JSON.parse(files.get(`/home/u/.tokenmeter/sessions/${id}.json`)!)

test('schreibt Limits, Kontext, Tokens und Kosten', async ($, on) => {
  const files = new Map<string, string>()
  mock.clock(on, { now: NOW })
  stubs(on, files)
  await $.turn.complete(turn(usage(1000, 200)))
  await $.turn.complete(turn(usage(10, 20), 'agent-1'))
  await $.turn.complete(turn())
  await $.session.measure(
    measure(0.5, [
      { kind: 'five_hour', percentUsed: 42.5, resetsAt: '2027-01-15T12:00:00Z' },
      { kind: 'seven_day', percentUsed: 71 },
    ]),
  )
  await $.session.measure(measure(0.75))
  const d = file(files)
  expect(d.slots[SLOT]).toEqual([1430, 0.75])
  expect(d.context).toEqual({ tokens: 84_000, window: WINDOW })
  expect(d.limits).toEqual({
    at: NOW,
    five_hour: { percent: 42.5, resetsAt: '2027-01-15T12:00:00Z' },
    seven_day: { percent: 71, resetsAt: null },
  })
  expect(d.updatedAt).toBe(NOW)
})

test('zählt bisherige Kosten einer schon laufenden Sitzung nicht mit', async ($, on) => {
  const files = new Map<string, string>()
  mock.clock(on, { now: NOW })
  stubs(on, files, { id: 'abc', usd: 4 })
  await $.session.measure(measure(4.5))
  expect(file(files).slots[SLOT]).toEqual([0, 0.5])
})

test('setzt eine gespeicherte Sitzung fort und wechselt nach /clear die Datei', async ($, on) => {
  const files = new Map<string, string>()
  const session = { id: 'abc', usd: 3 }
  mock.clock(on, { now: NOW })
  stubs(on, files, session)
  const old = String(Number(SLOT) - 500)
  files.set(
    '/home/u/.tokenmeter/sessions/abc.json',
    JSON.stringify({ version: 1, updatedAt: 1, lastCost: 2, limits: null, context: null, slots: { [old]: [5, 5], [SLOT]: [7, 1] } }),
  )
  await $.session.measure(measure(3))
  expect(file(files).slots).toEqual({ [SLOT]: [7, 2] })
  session.id = 'neu'
  await $.session.measure(measure(0.25))
  expect(file(files, 'neu').slots[SLOT]).toEqual([0, 0.25])
  expect(file(files).slots[SLOT]).toEqual([7, 2])
})

test('ein Schreibfehler stört die Sitzung nicht', async ($, on) => {
  mock.clock(on, { now: NOW })
  let attempts = 0
  stubs(on, new Map(), undefined, () => {
    attempts += 1
    throw new Error('Platte voll')
  })
  const answer = await $.turn.complete(turn(usage(1, 1)))
  expect(answer.text).toBe('ok')
  expect(attempts).toBe(1)
})
