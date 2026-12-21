import { describe, expect, it } from 'vitest'
import { timerLabel, timerRemaining, searchNotes, decodeFocusRecovery, type Note } from './workspace'
describe('focus countdown and notes search',()=>{
  it('uses deadline rather than counting interval ticks',()=>expect(timerRemaining(25000,13001)).toBe(12))
  it('clamps expired timers at zero',()=>expect(timerRemaining(1000,60000)).toBe(0))
  it('formats minutes and seconds',()=>expect(timerLabel(1501)).toBe('25:01'))
  it('matches note title and body without case sensitivity',()=>{const note:Note={id:'1',title:'Plan',body:'SQLite setup',projectId:null,updatedAt:''};expect(searchNotes([note],' sqlite ')).toEqual([note]);expect(searchNotes([note],'missing')).toEqual([])})
})

describe('focus recovery',()=>{
  const run={id:'focus',taskId:null,startedAt:'2026-12-21T00:00:00.000Z',total:1500,remaining:1200,deadline:Date.parse('2026-12-21T00:25:00.000Z')}
  it('recovers active and paused sessions',()=>{expect(decodeFocusRecovery(JSON.stringify({run,pending:null})).run).toEqual(run);expect(decodeFocusRecovery(JSON.stringify({run:{...run,deadline:null},pending:null})).run?.deadline).toBeNull()})
  it('discards invalid recovery records',()=>{expect(decodeFocusRecovery('{bad')).toEqual({run:null,pending:null});expect(decodeFocusRecovery(JSON.stringify({run:{...run,remaining:9000}})).run).toBeNull()})
  it('retries a finished session with its original id',()=>{const pending={id:'focus',taskId:null,startedAt:run.startedAt,endedAt:'2026-12-21T00:25:00.000Z',durationSeconds:1500};expect(decodeFocusRecovery(JSON.stringify({run:null,pending})).pending).toEqual(pending)})
})
