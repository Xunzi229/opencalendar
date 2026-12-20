import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

const source = await readFile(new URL('../src/renderer/src/updates.ts', import.meta.url), 'utf8')
const { outputText } = ts.transpileModule(source, {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
})
const { checkUpdate, newVersion, readUpdate } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
)

test('按数字比较正式版，预览版可升级至同号正式版，避免降级', () => {
  assert.equal(newVersion('0.2.9', '0.2.10'), '0.2.10')
  assert.equal(newVersion('0.2.10', '0.3.0'), '0.3.0')
  assert.equal(newVersion('0.2.6-preview.6', '0.2.6'), '0.2.6')
  assert.equal(newVersion('0.2.6', '0.2.6'), null)
  assert.equal(newVersion('1.0.0-preview.1', '0.9.9'), null)
  assert.equal(newVersion('0.2.6', null), null)
})

test('自动检查按本机日期去重，手动检查可重试，离线保留已知版本', async t => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'localStorage')
  const storage = new Map()
  Object.defineProperty(globalThis, 'localStorage', {
    configurable: true,
    value: { getItem: key => storage.get(key), setItem: (key, value) => storage.set(key, value) },
  })
  t.after(() => {
    if (original) Object.defineProperty(globalThis, 'localStorage', original)
    else delete globalThis.localStorage
  })
  let response = { tag_name: 'v0.2.7' }
  const fetch = t.mock.method(globalThis, 'fetch', async () => {
    if (!response) throw new Error('offline')
    return Response.json(response)
  })
  const first = await checkUpdate('2026-12-20', false)
  assert.equal(first.latest, '0.2.7')
  assert.deepEqual(await checkUpdate('2026-12-20', false), first)
  assert.equal(fetch.mock.callCount(), 1)
  response = null
  assert.deepEqual(await checkUpdate('2026-12-21', false),
    { date: '2026-12-21', latest: '0.2.7', failed: true })
  await checkUpdate('2026-12-21', false)
  assert.equal(fetch.mock.callCount(), 2)
  for (response of [
    { tag_name: 'v0.3.0', draft: true },
    { tag_name: 'v0.3.0', prerelease: true },
    { tag_name: 'v0.3.0-preview.1' },
    { tag_name: 'v0.3.0/path' },
  ]) {
    assert.equal((await checkUpdate('2026-12-21', true)).failed, true)
    assert.equal(readUpdate().latest, '0.2.7')
  }
  response = { tag_name: 'v0.3.0' }
  assert.deepEqual(await checkUpdate('2026-12-21', true),
    { date: '2026-12-21', latest: '0.3.0', failed: false })
})
