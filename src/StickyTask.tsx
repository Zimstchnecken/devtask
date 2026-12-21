import { useEffect, useState } from 'react'
import { Bell, Check, Clock, Pin, PinOff, X } from 'lucide-react'
import { listTasks, type Task } from './tasks'
import { listWorkspace } from './workspace'
import { deadlineLabel, isPinned, stickyAction, type StickyAction } from './sticky'
export function StickyTask({id}:{id:string}) {
 const [task,setTask]=useState<Task|null>(null),[settings,setSettings]=useState<Record<string,string>>({}),[error,setError]=useState(''),[loading,setLoading]=useState(true),[busy,setBusy]=useState(false)
 useEffect(()=>{let active=true;const refresh=async()=>{try{const [tasks,work]=await Promise.all([listTasks(),listWorkspace()]);if(active){setTask(tasks.find(t=>t.id===id&&t.status!=='done')||null);setSettings(work.settings)}}catch(e){if(active)setError(String(e))}finally{if(active)setLoading(false)}};void refresh();const timer=setInterval(refresh,2500);return()=>{active=false;clearInterval(timer)}},[id])
 const act=async(action:StickyAction)=>{setBusy(true);setError('');try{await stickyAction(id,action);if(action==='pin')setSettings(s=>({...s,['sticky_task:'+id]:'true'}))}catch(e){setError(String(e))}finally{setBusy(false)}}
 const pinned=isPinned(settings,id),due=task?deadlineLabel(task):'',urgent=!!task&&task.priority===3&&/^(Overdue|Due today|Due tomorrow)/.test(due)
 return <div className={'sticky-shell '+(settings.theme==='dark'?'sticky-dark ':'')+(urgent?'sticky-urgent':'')}>
 <header className="sticky-header"><span>{urgent?<Bell size={15}/>:<Pin size={15}/>} {urgent?'Important deadline':'Sticky task'}</span><button title={pinned?'Unpin task':'Dismiss reminder'} aria-label={pinned?'Unpin task':'Dismiss reminder'} disabled={busy} onClick={()=>void act(pinned?'unpin':'dismiss')}><X size={18}/></button></header>
 {error&&<div role="alert" className="sticky-error">{error}</div>}
 {task?<><section className="sticky-content"><span className={'sticky-priority p'+task.priority}>{['No priority','Low priority','Medium priority','High priority'][task.priority]}</span><h1>{task.title}</h1><div className="sticky-due"><Clock size={15}/>{due}</div>{task.details&&<p>{task.details}</p>}</section><footer className="sticky-actions"><button className="sticky-complete" disabled={busy} onClick={()=>void act('complete')}><Check size={15}/> Complete</button><button disabled={busy} onClick={()=>void act('snooze')} title="Snooze for 15 minutes"><Clock size={15}/> 15m</button><button disabled={busy} onClick={()=>void act(pinned?'unpin':'pin')} title={pinned?'Unpin':'Keep pinned'} aria-label={pinned?'Unpin':'Keep pinned'}>{pinned?<PinOff size={17}/>:<Pin size={17}/>}</button></footer></>:<section className="sticky-content">{loading?'Loading task…':'This task is no longer open.'}</section>}
 </div>
}
