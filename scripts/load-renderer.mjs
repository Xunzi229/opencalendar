import { runnerImport } from 'vite'

export async function loadRenderer(name) {
  const { module } = await runnerImport(`./src/renderer/src/${name}.ts`, { configFile: false })
  return module
}
