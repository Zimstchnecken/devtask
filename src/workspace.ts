import { invoke, isTauri } from '@tauri-apps/api/core'
export type Note={id:string;title:string;body:string;projectId:string|null;updatedAt:string}
export type FocusSession={id:string;taskId:string|null;startedAt:string;endedAt:string;durationSeconds:number}
export type Workspace={notes:Note[];sessions:FocusSession[];settings:Record<string,string>}
export type BackupResult={json:string;path:string}
export const emptyWorkspace:Workspace={notes:[],sessions:[],settings:{}}
export async function listWorkspace():Promise<Workspace>{return isTauri()?invoke('list_workspace'):emptyWorkspace}
async function write(command:string,args:Record<string,unknown>){if(!isTauri())throw Error('Open the native app to save data.');await invoke(command,args)}
export const saveNote=(note:Note)=>write('save_note',{note})
export const deleteNote=(id:string)=>write('delete_note',{id})
export const saveFocusSession=(session:FocusSession)=>write('save_focus_session',{session})
export const setSetting=(key:string,value:string)=>write('set_setting',{key,value})
export const databaseIntegrity=()=>invoke<string>('database_integrity')
export const exportBackup=()=>invoke<BackupResult>('export_backup')
export const listLocalBackups=()=>invoke<string[]>('list_local_backups')
export const readLocalBackup=(name:string)=>invoke<string>('read_local_backup',{name})
export const restoreBackup=(json:string)=>invoke<string>('restore_backup',{json})
export const newNote=():Note=>({id:crypto.randomUUID(),title:'',body:'',projectId:null,updatedAt:''})
export function timerRemaining(deadline:number,now:number){return Math.max(0,Math.ceil((deadline-now)/1000))}
export function timerLabel(seconds:number){return String(Math.floor(seconds/60)).padStart(2,'0')+':'+String(seconds%60).padStart(2,'0')}
export function searchNotes(notes:Note[],query:string){const q=query.trim().toLowerCase();return notes.filter(n=>(n.title+' '+n.body).toLowerCase().includes(q))}
