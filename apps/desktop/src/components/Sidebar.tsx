import { NavLink } from 'react-router-dom'
import { 
  Home, 
  Lock, 
  Unlock, 
  Database, 
  Key, 
  FolderOpen, 
  Eye,
  Settings,
  Dna
} from 'lucide-react'
import { cn } from '../lib/utils'

const navItems = [
  { path: '/', icon: Home, label: 'Dashboard' },
  { path: '/custom', icon: Dna, label: 'Custom' },
  { path: '/encrypt', icon: Lock, label: 'Encrypt' },
  { path: '/decrypt', icon: Unlock, label: 'Decrypt' },
  { path: '/databank', icon: Database, label: 'Databank' },
  { path: '/keys', icon: Key, label: 'Keys' },
  { path: '/workspace', icon: FolderOpen, label: 'Workspace' },
  { path: '/viewer', icon: Eye, label: 'Viewer' },
  { path: '/settings', icon: Settings, label: 'Settings' },
]

export default function Sidebar() {
  return (
    <aside className="w-64 bg-white dark:bg-gray-800 border-r border-gray-200 dark:border-gray-700 flex flex-col">
      {/* Logo */}
      <div className="p-6 border-b border-gray-200 dark:border-gray-700">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 bg-primary-500 rounded-xl flex items-center justify-center">
            <Dna className="w-6 h-6 text-white" />
          </div>
          <div>
            <h1 className="font-bold text-lg text-gray-900 dark:text-white">DNASSF</h1>
            <p className="text-xs text-gray-500 dark:text-gray-400">Secure DNA Storage</p>
          </div>
        </div>
      </div>

      {/* Navigation */}
      <nav className="flex-1 p-4 space-y-1">
        {navItems.map(({ path, icon: Icon, label }) => (
          <NavLink
            key={path}
            to={path}
            className={({ isActive }) =>
              cn(
                'flex items-center gap-3 px-4 py-3 rounded-lg transition-all duration-200',
                'text-gray-600 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-700',
                isActive && 'bg-primary-50 dark:bg-primary-900/30 text-primary-600 dark:text-primary-400 font-medium'
              )
            }
          >
            <Icon className="w-5 h-5" />
            <span>{label}</span>
          </NavLink>
        ))}
      </nav>

      {/* Footer */}
      <div className="p-4 border-t border-gray-200 dark:border-gray-700">
        <div className="text-xs text-gray-500 dark:text-gray-400 text-center">
          <p>BioPiracy v0.1.0</p>
          <p className="mt-1">AES-256-GCM • X25519</p>
        </div>
      </div>
    </aside>
  )
}
