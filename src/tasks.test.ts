import { describe, expect, it } from 'vitest'
import { filteredTasks, isTodayTask, todayKey, type Task } from './tasks'
const base: Task = {id:'test',title:'Review local schema',details:'SQLite',status:'todo',priority:3,dueAt:'2026-12-21',projectId:null}
describe('task filtering',()=>{
  it('uses local calendar dates',()=>expect(todayKey(new Date(2026,11,21,23))).toBe('2026-12-21'))
  it('includes overdue and undated tasks in Today',()=>{expect(isTodayTask({...base,dueAt:'2026-12-20'},'2026-12-21')).toBe(true);expect(isTodayTask({...base,dueAt:null},'2026-12-21')).toBe(true);expect(isTodayTask({...base,dueAt:'2026-12-22'},'2026-12-21')).toBe(false)})
  it('matches case-insensitive title and details and priority',()=>expect(filteredTasks([base],'SQLITE','High priority','2026-12-21')).toEqual([base]))
  it('filters completed tasks',()=>expect(filteredTasks([base,{...base,id:'b',status:'done'}],'','Completed','2026-12-21').map(t=>t.id)).toEqual(['b']))
})
