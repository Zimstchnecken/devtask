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

export type RunningFocus={id:string;startedAt:string;total:number;remaining:number;deadline:number|null;taskId:string|null}
export type FocusRecovery={run:RunningFocus|null;pending:FocusSession|null}
const RECOVERY_KEY='devtask.focus-recovery.v1'
const record=(v:unknown):v is Record<string,unknown>=>!!v&&typeof v==='object'&&!Array.isArray(v)
const iso=(v:unknown):v is string=>typeof v==='string'&&Number.isFinite(Date.parse(v))
const id=(v:unknown):v is string=>typeof v==='string'&&v.length>0&&v.length<=128
const optionalId=(v:unknown)=>v===null||id(v)
export function decodeFocusRecovery(raw:string|null):FocusRecovery{
  const empty={run:null,pending:null}
  if(!raw)return empty
  try{
    const v:unknown=JSON.parse(raw)
    if(!record(v))return empty
    const r=v.run,p=v.pending
    if(record(p)&&id(p.id)&&optionalId(p.taskId)&&iso(p.startedAt)&&iso(p.endedAt)&&Date.parse(p.endedAt)>Date.parse(p.startedAt)&&Number.isInteger(p.durationSeconds)&&Number(p.durationSeconds)>0&&Number(p.durationSeconds)<=3600)return {run:null,pending:p as FocusSession}
    if(record(r)&&id(r.id)&&iso(r.startedAt)&&optionalId(r.taskId)&&[900,1500,2700,3600].includes(Number(r.total))&&Number.isInteger(r.total)&&Number.isInteger(r.remaining)&&Number(r.remaining)>=0&&Number(r.remaining)<=Number(r.total)&&(r.deadline===null||(typeof r.deadline==='number'&&Number.isFinite(r.deadline)&&r.deadline>=Date.parse(r.startedAt)&&r.deadline<=8640000000000000)))return {run:r as RunningFocus,pending:null}
  }catch{/* invalid local recovery is ignored */}
  return empty
}
export function loadFocusRecovery():FocusRecovery{
  try{return decodeFocusRecovery(localStorage.getItem(RECOVERY_KEY))}catch{return {run:null,pending:null}}
}
export function saveFocusRecovery(value:FocusRecovery){
  try{if(value.run||value.pending)localStorage.setItem(RECOVERY_KEY,JSON.stringify(value));else localStorage.removeItem(RECOVERY_KEY)}catch{/* storage may be blocked; app still works */}
}
