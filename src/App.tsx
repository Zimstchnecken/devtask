import { useEffect, useState, type FormEvent } from 'react'
import { CalendarDays, CheckSquare, Clock, Folder, Goal, House, Menu, Moon, NotebookPen, Pin, Plus, Search, Settings, Sun, X } from 'lucide-react'
import { listen } from '@tauri-apps/api/event'
import { isTauri } from '@tauri-apps/api/core'
import { isPinned, stickySupported, stickyAction, stickyAutostart } from './sticky'
import { getFoundationStatus } from './native'
import { deleteTask, filteredTasks, listTasks, newTask, saveTask, todayKey, type Task } from './tasks'
import { emptyPlanner, listPlanner, type Planner } from './planner'
import { Projects, Goals, Calendar, ProjectSelect } from './PlannerViews'
import { emptyWorkspace, listWorkspace, setSetting, type Workspace } from './workspace'
import { Focus, Notes, SettingsView } from './WorkspaceViews'
const nav = [{name:'Today', icon:House},{name:'Tasks',icon:CheckSquare},{name:'Projects',icon:Folder},{name:'Goals',icon:Goal},{name:'Calendar',icon:CalendarDays},{name:'Focus',icon:Clock},{name:'Notes',icon:NotebookPen},{name:'Settings',icon:Settings}]
const priorities = ['None','Low','Medium','High']
export function App() {
  const [desktop,setDesktop]=useState(false)
  const [autostart,setAutostart]=useState<boolean|null>(null)
  useEffect(()=>{void stickySupported().then(s=>{setDesktop(s);if(s)void stickyAutostart().then(setAutostart).catch(()=>{})}).catch(()=>{})},[])
  useEffect(()=>{if(!isTauri())return;let active=true;const off=listen('sticky-changed',()=>{void Promise.all([listTasks(),listWorkspace()]).then(([t,w])=>{if(active){setTasks(t);setWorkspace(w)}}).catch(()=>{})});return()=>{active=false;void off.then(fn=>fn()).catch(()=>{})}},[])
  const [page,setPage] = useState('Today')
  const [previewDark,setPreviewDark] = useState(false)
  const [workspace,setWorkspace] = useState<Workspace>(emptyWorkspace)
  const [focusActive,setFocusActive] = useState(false)
  const [restoreEpoch,setRestoreEpoch] = useState(0)
  const dark=workspace.settings.theme ? workspace.settings.theme==='dark' : previewDark
  const [more,setMore] = useState(false)
  const [tasks,setTasks] = useState<Task[]>([])
  const [planner,setPlanner] = useState<Planner>(emptyPlanner)
  const [draft,setDraft] = useState<Task|null>(null)
  const [query,setQuery] = useState('')
  const [filter,setFilter] = useState('All')
  const [capture,setCapture] = useState('')
  const [error,setError] = useState('')
  const [busy,setBusy] = useState(false)
  const [ready,setReady] = useState(false)
  const [loading,setLoading] = useState(true)
  const day = todayKey()
  useEffect(() => { let active=true; getFoundationStatus().then(async s => { const [data,planning,work]=await Promise.all([listTasks(),listPlanner(),listWorkspace()]); if(active){setReady(!!s);setTasks(data);setPlanner(planning);setWorkspace(work)} }).catch(e=>{if(active)setError(String(e))}).finally(()=>{if(active)setLoading(false)}); return()=>{active=false} },[])
  const go=(p:string)=>{setPage(p);setMore(false);setDraft(null);setFilter('All');setQuery('')}
  const mutate=async (action:()=>Promise<void>)=>{setBusy(true);setError('');try{await action();const [data,planning,work]=await Promise.all([listTasks(),listPlanner(),listWorkspace()]);setTasks(data);setPlanner(planning);setWorkspace(work);return true}catch(e){setError(String(e));return false}finally{setBusy(false)}}
  const toggleTheme=()=>{if(ready)void mutate(()=>setSetting('theme',dark?'light':'dark'));else setPreviewDark(!dark)}
  const captureTask=async(e:FormEvent)=>{e.preventDefault();if(!capture.trim())return;if(await mutate(()=>saveTask(newTask(capture.trim(),day))))setCapture('')}
  const persist=async(e:FormEvent)=>{e.preventDefault();if(draft && await mutate(()=>saveTask({...draft,title:draft.title.trim()})))setDraft(null)}
  useEffect(()=>{
    const shortcuts=(e:KeyboardEvent)=>{
      if(e.defaultPrevented||e.repeat)return
      if(e.key==='Escape'){setMore(false);setDraft(null);return}
      const target=e.target as HTMLElement|null
      if(target?.isContentEditable||['INPUT','TEXTAREA','SELECT','BUTTON'].includes(target?.tagName||''))return
      if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='d'){e.preventDefault();if(!busy)toggleTheme();return}
      if(!e.ctrlKey&&!e.metaKey&&!e.altKey&&e.key.toLowerCase()==='n'&&ready&&!busy){
        if(page==='Today'){e.preventDefault();document.getElementById('quick-capture')?.focus()}
        else if(page==='Tasks'){e.preventDefault();setDraft(newTask())}
      }
    }
    window.addEventListener('keydown',shortcuts);return()=>window.removeEventListener('keydown',shortcuts)
  },[page,ready,busy,dark])
  const shown=filteredTasks(tasks,query,page==='Today'?'Today':filter,day)
  const rows=(items:Task[])=>items.length ? <ul className="task-list">{items.map(t=><li key={t.id}><input type="checkbox" aria-label={'Complete '+t.title} checked={t.status==='done'} disabled={busy||!ready} onChange={()=>void mutate(()=>saveTask({...t,status:t.status==='done'?'todo':'done'}))}/><button className={'task-title '+(t.status==='done'?'done':'')} onClick={()=>setDraft({...t})}>{t.title}<small>{planner.projects.find(p=>p.id===t.projectId)?.name||t.details}</small></button><span className={'priority p'+t.priority}>{t.status==='done'?'Done':priorities[t.priority]}</span><time>{t.dueAt?.slice(0,10)||'—'}</time>{desktop&&t.status!=='done'&&<button className={'task-pin '+(isPinned(workspace.settings,t.id)?'pinned':'')} title={isPinned(workspace.settings,t.id)?'Unpin sticky task':'Pin task to desktop'} aria-label={(isPinned(workspace.settings,t.id)?'Unpin ':'Pin ')+t.title} aria-pressed={isPinned(workspace.settings,t.id)} disabled={busy} onClick={()=>void mutate(()=>stickyAction(t.id,isPinned(workspace.settings,t.id)?'unpin':'pin'))}><Pin size={17}/></button>}</li>)}</ul>:<div className="empty"><CheckSquare size={27}/><strong>{loading?'Loading local tasks…':'No tasks here'}</strong><span>{query?'Try a different search.':'Add a task to start planning your day.'}</span></div>
  return <div className={'app '+(dark?'dark ':'')+(workspace.settings.reducedMotion==='true'?'reduce-motion':'')}>
    <aside className="sidebar"><div className="brand">DevTask <small>v0.1</small></div><nav aria-label="Desktop navigation">{nav.map(({name,icon:Icon})=><button key={name} aria-current={page===name?'page':undefined} onClick={()=>go(name)}><Icon size={18}/>{name}</button>)}</nav><div className="sidebar-footer"><span><i className="dot"/> {ready?'On this device':loading?'Connecting…':'Preview only'}</span><button onClick={toggleTheme} disabled={busy}>{dark?<Sun size={17}/>:<Moon size={17}/>} {dark?'Paper light':'Ink dark'}</button></div></aside>
    <main className="workspace"><header className="header"><div><h1>{page}</h1><span className="muted">{new Date().toLocaleDateString(undefined,{weekday:'long',month:'short',day:'numeric'})}</span></div><button className="mobile-theme" aria-label="Toggle appearance" onClick={toggleTheme} disabled={busy}>{dark?<Sun/>:<Moon/>}</button>{page==='Tasks'&&<button className="primary" disabled={!ready||busy} onClick={()=>setDraft(newTask())}><Plus size={17}/> New task</button>}</header>
    {error&&<div role="alert" className="error">{error}</div>}{!ready&&!loading&&<div className="notice">Preview mode. Open the installed DevTask application to save data.</div>}
    {page==='Today'&&<><form className="capture" onSubmit={captureTask}><input id="quick-capture" aria-label="Quick capture task" placeholder="Quick capture task" value={capture} onChange={e=>setCapture(e.target.value)}/><button className="primary" disabled={!ready||busy||!capture.trim()}><Plus size={17}/> Add task</button></form><div className="today-grid"><section className="panel"><div className="panel-head"><h2>Actionable tasks</h2><span className="muted">{shown.filter(x=>x.status!=='done').length} open</span></div>{rows(shown)}</section><section className="panel"><div className="panel-head"><h2>Schedule</h2></div>{planner.events.filter(e=>e.eventDate===day).map(e=><button className="event-row" key={e.id} onClick={()=>go('Calendar')}><small>{e.startTime} – {e.endTime}</small><strong>{e.title}</strong></button>)}{rows(tasks.filter(t=>t.dueAt?.slice(0,10)===day))}</section><section className="panel"><div className="panel-head"><h2>Progress</h2></div><div className="stats"><strong>{tasks.filter(t=>t.status==='done').length}</strong><span>Tasks completed</span><progress max={Math.max(1,tasks.length)} value={tasks.filter(t=>t.status==='done').length}/></div></section><section className="panel"><div className="panel-head"><h2>Focus</h2><button className="outline-button" onClick={()=>go('Focus')}>Open timer</button></div><div className="stats"><strong>{Math.floor(workspace.sessions.filter(s=>todayKey(new Date(s.endedAt))===day).reduce((a,s)=>a+s.durationSeconds,0)/60)} min</strong><span>Focused today</span></div></section></div></>}
    {page==='Tasks'&&<section className="panel"><div className="toolbar"><label className="search"><Search size={17}/><input placeholder="Search tasks" aria-label="Search tasks" value={query} onChange={e=>setQuery(e.target.value)}/></label><div className="filters">{['All','Today','High priority','Completed'].map(f=><button className={filter===f?'active':''} key={f} onClick={()=>setFilter(f)}>{f}</button>)}</div></div>{rows(shown)}</section>}
    {page==='Projects'&&<Projects data={planner} tasks={tasks} disabled={busy||!ready} mutate={mutate} rows={rows} addTask={id=>setDraft({...newTask(),projectId:id})}/>}
    {page==='Goals'&&<Goals data={planner} tasks={tasks} disabled={busy||!ready} mutate={mutate} rows={rows} addTask={id=>setDraft({...newTask(),projectId:id})}/>}
    {page==='Calendar'&&<Calendar data={planner} tasks={tasks} disabled={busy||!ready} mutate={mutate} rows={rows} addTask={id=>setDraft({...newTask(),projectId:id})}/>}
    <div hidden={page!=='Focus'}><Focus key={restoreEpoch} data={workspace} tasks={tasks} disabled={busy||!ready} mutate={mutate} onActive={setFocusActive}/></div>
    <div hidden={page!=='Notes'}><Notes key={restoreEpoch} data={workspace} tasks={tasks} projects={planner.projects} disabled={busy||!ready} mutate={mutate}/></div>
    {page==='Settings'&&desktop&&<section className="panel sticky-preferences"><div className="panel-head"><h2>Desktop sticky tasks</h2></div><label><input type="checkbox" checked={workspace.settings.deadlineReminders!=='false'} disabled={busy||!ready} onChange={e=>void mutate(()=>setSetting('deadlineReminders',String(e.target.checked)))}/> Automatically show high-priority tasks due tomorrow or earlier</label><label><input type="checkbox" checked={autostart===true} disabled={busy||autostart===null} onChange={e=>{const enabled=e.target.checked;void mutate(async()=>setAutostart(await stickyAutostart(enabled)))}}/> Start DevTask automatically when I sign in</label><p className="muted">Closing the main window keeps DevTask in the system tray. Choose Quit to end reminders.</p><div className="row-actions">{tasks.filter(t=>t.status!=='done'&&isPinned(workspace.settings,t.id)).map(t=><button key={t.id} className="outline-button" onClick={()=>void mutate(()=>stickyAction(t.id,'show'))}><Pin size={14}/> {t.title}</button>)}</div></section>}{page==='Settings'&&<SettingsView data={workspace} disabled={busy||!ready} mutate={mutate} dark={dark} focusActive={focusActive} restored={()=>setRestoreEpoch(n=>n+1)}/>}
    </main>
    {draft&&<aside className="inspector" aria-label="Task details"><div className="panel-head"><h2>Task details</h2><button aria-label="Close task details" onClick={()=>setDraft(null)}><X size={20}/></button></div><form onSubmit={persist}><label>Title<input required maxLength={1000} value={draft.title} onChange={e=>setDraft({...draft,title:e.target.value})}/></label><label>Project<ProjectSelect projects={planner.projects} value={draft.projectId} onChange={projectId=>setDraft({...draft,projectId})}/></label><label>Priority<select value={draft.priority} onChange={e=>setDraft({...draft,priority:+e.target.value})}>{priorities.map((p,i)=><option key={p} value={i}>{p}</option>)}</select></label><label>Due date<input type="date" value={draft.dueAt?.slice(0,10)||''} onChange={e=>setDraft({...draft,dueAt:e.target.value||null})}/></label><label>Status<select value={draft.status} onChange={e=>setDraft({...draft,status:e.target.value as Task['status']})}><option value="todo">To do</option><option value="doing">In progress</option><option value="done">Done</option></select></label><label>Notes<textarea rows={5} value={draft.details} onChange={e=>setDraft({...draft,details:e.target.value})}/></label><div className="row-actions">{tasks.some(t=>t.id===draft.id)&&<button type="button" className="danger" disabled={busy} onClick={async()=>{if(window.confirm('Delete this task?')&&await mutate(()=>deleteTask(draft.id)))setDraft(null)}}>Delete</button>}<button className="primary" disabled={busy||!ready||!draft.title.trim()}>Save changes</button></div></form></aside>}
    {more&&<div className="more-sheet" role="dialog" aria-label="More modules"><button onClick={()=>setMore(false)} aria-label="Close menu"><X/></button>{nav.filter(n=>['Projects','Goals','Notes','Settings'].includes(n.name)).map(({name,icon:Icon})=><button key={name} onClick={()=>go(name)}><Icon size={19}/>{name}</button>)}</div>}
    <nav className="bottom-nav" aria-label="Mobile navigation">{nav.filter(n=>['Today','Tasks','Calendar','Focus'].includes(n.name)).map(({name,icon:Icon})=><button key={name} aria-current={page===name?'page':undefined} onClick={()=>go(name)}><Icon size={20}/>{name}</button>)}<button aria-expanded={more} onClick={()=>setMore(!more)}><Menu size={20}/>More</button></nav>
  </div>
}
