import { invoke, isTauri } from '@tauri-apps/api/core'
export type Task = { id: string; title: string; details: string; status: 'todo'|'doing'|'done'; priority: number; dueAt: string|null; projectId: string|null }
export const todayKey = (date = new Date()) => [date.getFullYear(), String(date.getMonth()+1).padStart(2,'0'), String(date.getDate()).padStart(2,'0')].join('-')
export const isTodayTask = (task: Task, day: string) => !task.dueAt || task.dueAt.slice(0,10) <= day
export function filteredTasks(tasks: Task[], query: string, filter: string, day: string) {
  const q = query.trim().toLowerCase()
  return tasks.filter(t => (!q || (t.title+' '+t.details).toLowerCase().includes(q)) && (filter === 'All' || (filter === 'Today' && isTodayTask(t, day)) || (filter === 'High priority' && t.priority === 3) || (filter === 'Completed' && t.status === 'done')))
}
export async function listTasks(): Promise<Task[]> {
  if (!isTauri()) return []
  return invoke('list_tasks')
}
export async function saveTask(task: Task): Promise<void> {
  if (!isTauri()) throw new Error('Open DevTask as a native application to save tasks.')
  await invoke('save_task', { task })
}
export async function deleteTask(id: string): Promise<void> {
  if (!isTauri()) throw new Error('Open DevTask as a native application to delete tasks.')
  await invoke('delete_task', { id })
}
export function newTask(title = '', dueAt: string|null = null): Task {
  return { id: globalThis.crypto.randomUUID(), title, details: '', status: 'todo', priority: 0, dueAt, projectId: null }
}
