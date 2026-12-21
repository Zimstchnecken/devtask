import { describe, expect, it } from 'vitest'
import { timerLabel, timerRemaining, searchNotes, type Note } from './workspace'
describe('focus countdown and notes search',()=>{
  it('uses deadline rather than counting interval ticks',()=>expect(timerRemaining(25000,13001)).toBe(12))
  it('clamps expired timers at zero',()=>expect(timerRemaining(1000,60000)).toBe(0))
  it('formats minutes and seconds',()=>expect(timerLabel(1501)).toBe('25:01'))
  it('matches note title and body without case sensitivity',()=>{const note:Note={id:'1',title:'Plan',body:'SQLite setup',projectId:null,updatedAt:''};expect(searchNotes([note],' sqlite ')).toEqual([note]);expect(searchNotes([note],'missing')).toEqual([])})
})
