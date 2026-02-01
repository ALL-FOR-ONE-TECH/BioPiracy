import { useState, useEffect } from 'react'
import { Link } from 'react-router-dom'
import {
  Lock, Unlock, Database, Key, TrendingUp,
  FileText, Shield, Clock, ArrowRight
} from 'lucide-react'
import { AreaChart, Area, XAxis, YAxis, Tooltip, ResponsiveContainer } from 'recharts'
import { formatBytes, formatDate } from '../lib/utils'

interface DatabankStats {
  totalFiles: number
  totalSize: number
  compressionRatio: number
  encryptedToday: number
}

interface RecentFile {
  id: number
  name: string
  date: string
  size: number
}

// Default activity data (could be enhanced with real tracking later)
const defaultActivityData = [
  { date: 'Mon', files: 0 },
  { date: 'Tue', files: 0 },
  { date: 'Wed', files: 0 },
  { date: 'Thu', files: 0 },
  { date: 'Fri', files: 0 },
  { date: 'Sat', files: 0 },
  { date: 'Sun', files: 0 },
]

export default function Dashboard() {
  const [stats, setStats] = useState<DatabankStats>({
    totalFiles: 0,
    totalSize: 0,
    compressionRatio: 0,
    encryptedToday: 0,
  })
  const [recentFiles, setRecentFiles] = useState<RecentFile[]>([])
  const [activityData, setActivityData] = useState(defaultActivityData)

  useEffect(() => {
    // Fetch real stats from backend using dynamic import
    const loadData = async () => {
      try {
        const { invoke } = await import('@tauri-apps/api/tauri')

        const statsData = await invoke<DatabankStats>('get_databank_stats')
        setStats(statsData)

        const files = await invoke<{ file_id: string; file_path: string; created_at: string; size: number }[]>('list_databank', { filter: null })
        const recent = files.slice(0, 3).map((f, i) => ({
          id: i + 1,
          name: f.file_id,
          date: f.created_at,
          size: f.size,
        }))
        setRecentFiles(recent)

        // Update activity based on file count
        if (files.length > 0) {
          const today = new Date().getDay()
          const newActivity = [...defaultActivityData]
          newActivity[today === 0 ? 6 : today - 1].files = files.length
          setActivityData(newActivity)
        }
      } catch (err) {
        console.error('Failed to fetch data:', err)
      }
    }
    loadData()
  }, [])

  return (
    <div className="space-y-6">
      {/* Welcome Banner */}
      <div className="card p-6 bg-gradient-to-r from-primary-500 to-primary-600">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold text-white">Welcome to DNASSF</h1>
            <p className="text-primary-100 mt-1">
              Secure DNA sequence storage and transport system
            </p>
          </div>
          <Shield className="w-16 h-16 text-white/30" />
        </div>
      </div>

      {/* Quick Actions */}
      <div className="grid grid-cols-4 gap-4">
        <Link to="/encrypt" className="card p-4 hover:shadow-md transition-shadow group">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 bg-green-100 dark:bg-green-900/30 rounded-lg flex items-center justify-center">
              <Lock className="w-5 h-5 text-green-600 dark:text-green-400" />
            </div>
            <div>
              <h3 className="font-medium text-gray-900 dark:text-white">Encrypt</h3>
              <p className="text-sm text-gray-500">Secure your DNA files</p>
            </div>
          </div>
          <ArrowRight className="w-4 h-4 text-gray-400 group-hover:text-primary-500 mt-2 ml-auto transition-colors" />
        </Link>

        <Link to="/decrypt" className="card p-4 hover:shadow-md transition-shadow group">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 bg-blue-100 dark:bg-blue-900/30 rounded-lg flex items-center justify-center">
              <Unlock className="w-5 h-5 text-blue-600 dark:text-blue-400" />
            </div>
            <div>
              <h3 className="font-medium text-gray-900 dark:text-white">Decrypt</h3>
              <p className="text-sm text-gray-500">Access encrypted files</p>
            </div>
          </div>
          <ArrowRight className="w-4 h-4 text-gray-400 group-hover:text-primary-500 mt-2 ml-auto transition-colors" />
        </Link>

        <Link to="/databank" className="card p-4 hover:shadow-md transition-shadow group">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 bg-purple-100 dark:bg-purple-900/30 rounded-lg flex items-center justify-center">
              <Database className="w-5 h-5 text-purple-600 dark:text-purple-400" />
            </div>
            <div>
              <h3 className="font-medium text-gray-900 dark:text-white">Databank</h3>
              <p className="text-sm text-gray-500">Browse stored files</p>
            </div>
          </div>
          <ArrowRight className="w-4 h-4 text-gray-400 group-hover:text-primary-500 mt-2 ml-auto transition-colors" />
        </Link>

        <Link to="/keys" className="card p-4 hover:shadow-md transition-shadow group">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 bg-amber-100 dark:bg-amber-900/30 rounded-lg flex items-center justify-center">
              <Key className="w-5 h-5 text-amber-600 dark:text-amber-400" />
            </div>
            <div>
              <h3 className="font-medium text-gray-900 dark:text-white">Keys</h3>
              <p className="text-sm text-gray-500">Manage encryption keys</p>
            </div>
          </div>
          <ArrowRight className="w-4 h-4 text-gray-400 group-hover:text-primary-500 mt-2 ml-auto transition-colors" />
        </Link>
      </div>

      {/* Stats Grid */}
      <div className="grid grid-cols-4 gap-4">
        <div className="card p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Total Files</p>
              <p className="text-2xl font-bold text-gray-900 dark:text-white">{stats.totalFiles}</p>
            </div>
            <FileText className="w-8 h-8 text-gray-300 dark:text-gray-600" />
          </div>
        </div>

        <div className="card p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Storage Used</p>
              <p className="text-2xl font-bold text-gray-900 dark:text-white">
                {formatBytes(stats.totalSize)}
              </p>
            </div>
            <Database className="w-8 h-8 text-gray-300 dark:text-gray-600" />
          </div>
        </div>

        <div className="card p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Compression Ratio</p>
              <p className="text-2xl font-bold text-gray-900 dark:text-white">
                {stats.compressionRatio}x
              </p>
            </div>
            <TrendingUp className="w-8 h-8 text-gray-300 dark:text-gray-600" />
          </div>
        </div>

        <div className="card p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Encrypted Today</p>
              <p className="text-2xl font-bold text-gray-900 dark:text-white">
                {stats.encryptedToday}
              </p>
            </div>
            <Lock className="w-8 h-8 text-gray-300 dark:text-gray-600" />
          </div>
        </div>
      </div>

      {/* Activity Chart & Recent Files */}
      <div className="grid grid-cols-2 gap-6">
        <div className="card p-6">
          <h3 className="font-semibold text-gray-900 dark:text-white mb-4">
            Weekly Activity
          </h3>
          <ResponsiveContainer width="100%" height={200}>
            <AreaChart data={activityData}>
              <defs>
                <linearGradient id="colorFiles" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="5%" stopColor="#22c55e" stopOpacity={0.3} />
                  <stop offset="95%" stopColor="#22c55e" stopOpacity={0} />
                </linearGradient>
              </defs>
              <XAxis dataKey="date" axisLine={false} tickLine={false} />
              <YAxis axisLine={false} tickLine={false} />
              <Tooltip />
              <Area
                type="monotone"
                dataKey="files"
                stroke="#22c55e"
                fillOpacity={1}
                fill="url(#colorFiles)"
              />
            </AreaChart>
          </ResponsiveContainer>
        </div>

        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-gray-900 dark:text-white">
              Recent Files
            </h3>
            <Link to="/databank" className="text-sm text-primary-600 hover:text-primary-700">
              View all
            </Link>
          </div>
          <div className="space-y-3">
            {recentFiles.map(file => (
              <div
                key={file.id}
                className="flex items-center justify-between p-3 bg-gray-50 dark:bg-gray-700/50 rounded-lg"
              >
                <div className="flex items-center gap-3">
                  <div className="w-8 h-8 bg-primary-100 dark:bg-primary-900/30 rounded flex items-center justify-center">
                    <Lock className="w-4 h-4 text-primary-600 dark:text-primary-400" />
                  </div>
                  <div>
                    <p className="font-medium text-gray-900 dark:text-white text-sm">
                      {file.name}
                    </p>
                    <p className="text-xs text-gray-500 flex items-center gap-1">
                      <Clock className="w-3 h-3" />
                      {formatDate(file.date)}
                    </p>
                  </div>
                </div>
                <span className="text-sm text-gray-500">{formatBytes(file.size)}</span>
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Security Info */}
      <div className="card p-6 bg-gray-50 dark:bg-gray-800/50">
        <h3 className="font-semibold text-gray-900 dark:text-white mb-3">
          Security Features
        </h3>
        <div className="grid grid-cols-3 gap-4 text-sm">
          <div className="flex items-start gap-2">
            <div className="w-5 h-5 bg-green-500 rounded-full flex items-center justify-center flex-shrink-0 mt-0.5">
              <span className="text-white text-xs">✓</span>
            </div>
            <div>
              <p className="font-medium text-gray-900 dark:text-white">AES-256-GCM</p>
              <p className="text-gray-500">Military-grade encryption</p>
            </div>
          </div>
          <div className="flex items-start gap-2">
            <div className="w-5 h-5 bg-green-500 rounded-full flex items-center justify-center flex-shrink-0 mt-0.5">
              <span className="text-white text-xs">✓</span>
            </div>
            <div>
              <p className="font-medium text-gray-900 dark:text-white">X25519 Key Exchange</p>
              <p className="text-gray-500">Modern elliptic curve</p>
            </div>
          </div>
          <div className="flex items-start gap-2">
            <div className="w-5 h-5 bg-green-500 rounded-full flex items-center justify-center flex-shrink-0 mt-0.5">
              <span className="text-white text-xs">✓</span>
            </div>
            <div>
              <p className="font-medium text-gray-900 dark:text-white">Per-File Keys</p>
              <p className="text-gray-500">Unique key per encryption</p>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
