import { describe, expect, it } from 'vitest'
import { foundationSchema } from './native'
describe('native response boundary', () => {
  it('accepts valid status', () => expect(foundationSchema.safeParse({version:'0.1.0',schemaVersion:1}).success).toBe(true))
  it('rejects invalid status', () => expect(foundationSchema.safeParse({version:'0.1.0',schemaVersion:-1}).success).toBe(false))
})
