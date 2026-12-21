import { invoke, isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { todayKey, type Task } from './tasks'
export type StickyAction = 'pin'|'unpin'|'show'|'snooze'|'complete'|'dismiss'
export const stickySupported = () => isTauri() ? invoke<boolean>('sticky_supported') : Promise.resolve(false)
export const stickyAction = (id:string, action:StickyAction) => invoke<void>('sticky_action',{id,action})
export const isPinned = (settings:Record<string,string>, id:string) => settings['sticky_task:'+id]==='true'
export const stickyId = () => { if (!isTauri()) return null; const label=getCurrentWindow().label; return label.startsWith('sticky-') ? label.slice(7) : null }
export function deadlineLabel(task:Task, now=new Date()) {
 const due=task.dueAt?.slice(0,10); if(!due)return 'No deadline'
 const today=todayKey(now); const next=new Date(now);next.setDate(next.getDate()+1)
 return due<today?'Overdue · '+due:due===today?'Due today':due===todayKey(next)?'Due tomorrow':'Due '+due
}

export const stickyAutostart = (enabled:boolean|null=null) => invoke<boolean>('sticky_autostart',{enabled})
