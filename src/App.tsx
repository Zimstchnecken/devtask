import { useEffect, useState } from 'react'
import { getFoundationStatus } from './native'
import { CheckCircle2, Database, Laptop } from 'lucide-react'
export function App() {
  const [status, setStatus] = useState('Checking native runtime…')
  useEffect(() => {
    let active = true
    getFoundationStatus().then(value => {
      if (active) setStatus(value ? `Native runtime connected · v${value.version} · schema ${value.schemaVersion}` : 'Browser development preview · native runtime unavailable')
    }).catch(() => { if (active) setStatus('Native initialization check failed. Restart the application and check the development logs.') })
    return () => { active = false }
  }, [])
  return <main className="shell">
    <div className="mark"><CheckCircle2 size={32}/></div>
    <h1>DevTask</h1>
    <p>Desktop and mobile application foundation</p>
    <section aria-live="polite"><Laptop size={20}/><span>{status}</span></section>
    <section><Database size={20}/><span>SQLite local database foundation. Feature modules will follow the approved UI/UX design.</span></section>
  </main>
}
