import { useState, useEffect } from 'react'
import { Database, Search, Trash2, Download, Eye, RefreshCw } from 'lucide-react'
import Modal from '../components/Modal'
import { formatBytes, formatDate } from '../lib/utils'

interface FileEntry {
  id: number
  fileId: string
  filePath: string
  createdAt: string
  size: number
  fingerprint: string
  notes?: string
}

interface BackendFile {
  file_id: string
  file_path: string
  created_at: string
  size: number
  fingerprint: string
  notes?: string
}

export default function Databank() {
  const [files, setFiles] = useState<FileEntry[]>([])
  const [searchQuery, setSearchQuery] = useState('')
  const [selectedFile, setSelectedFile] = useState<FileEntry | null>(null)
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false)
  const [isLoading, setIsLoading] = useState(false)
  const [error, setError] = useState('')

  const loadFiles = async () => {
    setIsLoading(true)
    setError('')
    try {
      const { invoke } = await import('@tauri-apps/api/tauri')
      const backendFiles = await invoke<BackendFile[]>('list_databank', { filter: null })
      const mappedFiles = backendFiles.map((f, i) => ({
        id: i + 1,
        fileId: f.file_id,
        filePath: f.file_path,
        createdAt: f.created_at,
        size: f.size,
        fingerprint: f.fingerprint,
        notes: f.notes,
      }))
      setFiles(mappedFiles)
    } catch (err) {
      console.error('Failed to load databank:', err)
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setIsLoading(false)
    }
  }

  useEffect(() => {
    console.log('Databank component mounted')
    loadFiles().catch(err => console.error('loadFiles failed:', err))
  }, [])

  const filteredFiles = files.filter(f => {
    if (!f || !f.fileId) return false
    return f.fileId.toLowerCase().includes(searchQuery.toLowerCase()) ||
      f.notes?.toLowerCase().includes(searchQuery.toLowerCase())
  })

  const handleDelete = (file: FileEntry) => {
    setSelectedFile(file)
    setShowDeleteConfirm(true)
  }

  const confirmDelete = async () => {
    if (selectedFile) {
      try {
        const { invoke } = await import('@tauri-apps/api/tauri')
        await invoke('delete_from_databank', { id: selectedFile.id })
        setFiles(files.filter(f => f.id !== selectedFile.id))
      } catch (err) {
        console.error('Failed to delete:', err)
      }
      setShowDeleteConfirm(false)
      setSelectedFile(null)
    }
  }

  const totalSize = files.reduce((sum, f) => sum + f.size, 0)

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
            <Database className="w-7 h-7 text-purple-500" />
            Databank
          </h1>
          <p className="text-gray-500 dark:text-gray-400 mt-1">
            {files.length} files • {formatBytes(totalSize)} total
          </p>
        </div>
        <button onClick={loadFiles} disabled={isLoading} className="btn btn-secondary flex items-center gap-2">
          <RefreshCw className={`w-4 h-4 ${isLoading ? 'animate-spin' : ''}`} />
          {isLoading ? 'Loading...' : 'Refresh'}
        </button>
      </div>

      {/* Error Display */}
      {error && (
        <div className="p-4 bg-red-50 dark:bg-red-900/30 border border-red-300 dark:border-red-700 rounded-lg text-red-700 dark:text-red-300">
          Failed to load databank: {error}
        </div>
      )}

      {/* Search */}
      <div className="card p-4">
        <div className="relative">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder="Search files..."
            className="input pl-10"
          />
        </div>
      </div>

      {/* File Table */}
      <div className="card overflow-hidden">
        <table className="w-full">
          <thead className="bg-gray-50 dark:bg-gray-700/50">
            <tr>
              <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">File</th>
              <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">Date</th>
              <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">Size</th>
              <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">Fingerprint</th>
              <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-200 dark:divide-gray-700">
            {filteredFiles.map(file => (
              <tr key={file.id} className="hover:bg-gray-50 dark:hover:bg-gray-700/30">
                <td className="px-6 py-4">
                  <div>
                    <p className="font-medium text-gray-900 dark:text-white">{file.fileId}</p>
                    {file.notes && <p className="text-sm text-gray-500">{file.notes}</p>}
                  </div>
                </td>
                <td className="px-6 py-4 text-sm text-gray-500 dark:text-gray-400">
                  {formatDate(file.createdAt)}
                </td>
                <td className="px-6 py-4 text-sm text-gray-500 dark:text-gray-400">
                  {formatBytes(file.size)}
                </td>
                <td className="px-6 py-4 font-mono text-sm text-gray-500 dark:text-gray-400">
                  {file.fingerprint}
                </td>
                <td className="px-6 py-4 text-right space-x-2">
                  <button className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg" title="View">
                    <Eye className="w-4 h-4 text-gray-500" />
                  </button>
                  <button className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg" title="Download">
                    <Download className="w-4 h-4 text-gray-500" />
                  </button>
                  <button onClick={() => handleDelete(file)} className="p-2 hover:bg-red-100 dark:hover:bg-red-900/30 rounded-lg" title="Delete">
                    <Trash2 className="w-4 h-4 text-red-500" />
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {isLoading && (
          <div className="p-8 text-center text-gray-500">Loading files...</div>
        )}
        {!isLoading && filteredFiles.length === 0 && (
          <div className="p-8 text-center text-gray-500">No files found</div>
        )}
      </div>

      {/* Delete Confirmation Modal */}
      <Modal isOpen={showDeleteConfirm} onClose={() => setShowDeleteConfirm(false)} title="Delete File">
        <p className="text-gray-600 dark:text-gray-400 mb-4">
          Are you sure you want to delete <strong>{selectedFile?.fileId}</strong>? This action cannot be undone.
        </p>
        <div className="flex gap-3 justify-end">
          <button onClick={() => setShowDeleteConfirm(false)} className="btn btn-secondary">Cancel</button>
          <button onClick={confirmDelete} className="btn btn-danger">Delete</button>
        </div>
      </Modal>
    </div>
  )
}
