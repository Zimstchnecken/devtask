import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App'
import { StickyTask } from './StickyTask'
import { stickyId } from './sticky'
import './styles.css'
const id=stickyId()
createRoot(document.getElementById('root')!).render(<StrictMode>{id?<StickyTask id={id}/>:<App />}</StrictMode>)
