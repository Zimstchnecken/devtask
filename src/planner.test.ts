import { describe, expect, it } from 'vitest'
import { calendarDays, percent, shiftDay, shiftMonth } from './planner'
describe('planner calendar and progress',()=>{
  it('keeps a complete month grid including leap days',()=>{const days=calendarDays('2024-02-14',false);expect(days).toHaveLength(42);expect(days[0]).toBe('2024-01-28');expect(days).toContain('2024-02-29')})
  it('uses Sunday to Saturday weeks',()=>expect(calendarDays('2026-12-21',true)).toEqual(['2026-12-20','2026-12-21','2026-12-22','2026-12-23','2026-12-24','2026-12-25','2026-12-26']))
  it('shifts dates across month and year boundaries',()=>{expect(shiftDay('2026-12-31',1)).toBe('2027-01-01');expect(shiftMonth('2026-01-31',1)).toBe('2026-02-01')})
  it('calculates real completion, including empty goals',()=>{expect(percent(2,3)).toBe(67);expect(percent(0,0)).toBe(0)})
})
