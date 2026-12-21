import { describe, expect, it } from 'vitest'
import { deadlineLabel, isPinned } from './sticky'
import type { Task } from './tasks'
const task:Task={id:'one',title:'Assignment',details:'',priority:3,status:'todo',dueAt:'2026-12-22',projectId:null}
describe('desktop sticky notes',()=>{
 it('pins individual tasks independently',()=>{const settings={'sticky_task:one':'true','sticky_task:two':'true'};expect(isPinned(settings,'one')).toBe(true);expect(isPinned(settings,'two')).toBe(true);expect(isPinned(settings,'three')).toBe(false)})
 it('distinguishes tomorrow, today, and overdue using local dates',()=>{
 const now=new Date(2026,11,21,12)
 expect(deadlineLabel(task,now)).toBe('Due tomorrow')
 expect(deadlineLabel({...task,dueAt:'2026-12-21'},now)).toBe('Due today')
 expect(deadlineLabel({...task,dueAt:'2026-12-20'},now)).toBe('Overdue · 2026-12-20')
 expect(deadlineLabel({...task,dueAt:null},now)).toBe('No deadline')
 })
})
