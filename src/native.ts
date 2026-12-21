import { invoke, isTauri } from '@tauri-apps/api/core'
import { z } from 'zod'
export const foundationSchema = z.object({ version: z.string(), schemaVersion: z.number().int().nonnegative() })
export async function getFoundationStatus() {
  if (!isTauri()) return null
  return foundationSchema.parse(await invoke('foundation_status'))
}
