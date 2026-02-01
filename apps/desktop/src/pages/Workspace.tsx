import { useState } from 'react'
import { FolderOpen, Plus, FileText, Download, Trash2 } from 'lucide-react'
import Modal from '../components/Modal'
import { formatDate } from '../lib/utils'

interface Sequence {
  id: string
  label: string
  length: number
  gcContent: number
  addedAt: string
}

interface WorkspaceData {
  name: string
  owner: string
  createdAt: string
  sequences: Sequence[]
}

export default function Workspace() {
  const [workspace, setWorkspace] = useState<WorkspaceData | null>(null)
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showOpenModal, setShowOpenModal] = useState(false)
  const [workspaceName, setWorkspaceName] = useState('')
  const [secretKey, setSecretKey] = useState('')
  const [workspacePath, setWorkspacePath] = useState('')
  const [isLoading, setIsLoading] = useState(false)
  const [error, setError] = useState('')
  const [generatedKey, setGeneratedKey] = useState('')

  const createWorkspace = async () => {
    if (!workspaceName) {
      setError('Please enter a workspace name')
      return
    }
    setIsLoading(true)
    setError('')
    try {
      const { save } = await import('@tauri-apps/api/dialog')
      const path = await save({
        defaultPath: `${workspaceName.replace(/\s+/g, '_')}.workspace`,
        filters: [{ name: 'Workspace', extensions: ['workspace'] }]
      })
      if (!path) {
        setIsLoading(false)
        return
      }

      const { invoke } = await import('@tauri-apps/api/tauri')
      await invoke('create_workspace', {
        path,
        name: workspaceName,
        owner: 'current_user',
        recipientPub: null,
      })

      setWorkspace({
        name: workspaceName,
        owner: 'current_user',
        createdAt: new Date().toISOString(),
        sequences: [],
      })
      setWorkspacePath(path)
      setShowCreateModal(false)
      setWorkspaceName('')
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setIsLoading(false)
    }
  }

  const openWorkspace = async () => {
    if (!secretKey) {
      setError('Please enter the secret key')
      return
    }
    setIsLoading(true)
    setError('')
    try {
      const { open } = await import('@tauri-apps/api/dialog')
      const path = await open({
        filters: [{ name: 'Workspace', extensions: ['workspace'] }],
        multiple: false,
      })
      if (!path || Array.isArray(path)) {
        setIsLoading(false)
        return
      }

      const { invoke } = await import('@tauri-apps/api/tauri')
      const info = await invoke<{ name: string; owner: string; created_at: string; sequence_count: number }>('open_workspace', {
        path,
        secretKey,
      })

      setWorkspace({
        name: info.name,
        owner: info.owner,
        createdAt: info.created_at,
        sequences: [],
      })
      setWorkspacePath(path)
      setShowOpenModal(false)
      setSecretKey('')
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setIsLoading(false)
    }
  }

  const closeWorkspace = () => {
    setWorkspace(null)
    setWorkspacePath('')
    setGeneratedKey('')
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
            <FolderOpen className="w-7 h-7 text-indigo-500" />
            Workspace
          </h1>
          <p className="text-gray-500 dark:text-gray-400 mt-1">
            Manage encrypted sequence collections
          </p>
        </div>
        {!workspace && (
          <div className="flex gap-3">
            <button onClick={() => setShowOpenModal(true)} className="btn btn-secondary">
              Open Workspace
            </button>
            <button onClick={() => setShowCreateModal(true)} className="btn btn-primary flex items-center gap-2">
              <Plus className="w-4 h-4" /> New Workspace
            </button>
          </div>
        )}
      </div>

      {workspace ? (
        <>
          {/* Workspace Header */}
          <div className="card p-6">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-xl font-semibold text-gray-900 dark:text-white">{workspace.name}</h2>
                <p className="text-sm text-gray-500">Owner: {workspace.owner} • Created: {formatDate(workspace.createdAt)}</p>
              </div>
              <div className="flex gap-2">
                <button className="btn btn-secondary">Add Sequence</button>
                <button className="btn btn-secondary">Add Attachment</button>
                <button onClick={closeWorkspace} className="btn btn-danger">Close</button>
              </div>
            </div>
          </div>

          {/* Sequences Table */}
          <div className="card overflow-hidden">
            <div className="px-6 py-4 border-b border-gray-200 dark:border-gray-700">
              <h3 className="font-semibold text-gray-900 dark:text-white flex items-center gap-2">
                <FileText className="w-5 h-5" /> Sequences ({workspace.sequences.length})
              </h3>
            </div>
            <table className="w-full">
              <thead className="bg-gray-50 dark:bg-gray-700/50">
                <tr>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Label</th>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Length</th>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">GC Content</th>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">Added</th>
                  <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 uppercase">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-200 dark:divide-gray-700">
                {workspace.sequences.map(seq => (
                  <tr key={seq.id} className="hover:bg-gray-50 dark:hover:bg-gray-700/30">
                    <td className="px-6 py-4 font-medium text-gray-900 dark:text-white">{seq.label}</td>
                    <td className="px-6 py-4 text-gray-500">{seq.length.toLocaleString()} bp</td>
                    <td className="px-6 py-4 text-gray-500">{seq.gcContent.toFixed(1)}%</td>
                    <td className="px-6 py-4 text-gray-500">{formatDate(seq.addedAt)}</td>
                    <td className="px-6 py-4 text-right space-x-2">
                      <button className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg" title="Export">
                        <Download className="w-4 h-4 text-gray-500" />
                      </button>
                      <button className="p-2 hover:bg-red-100 dark:hover:bg-red-900/30 rounded-lg" title="Remove">
                        <Trash2 className="w-4 h-4 text-red-500" />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {workspace.sequences.length === 0 && (
              <div className="p-8 text-center text-gray-500">No sequences yet. Add your first sequence!</div>
            )}
          </div>
        </>
      ) : (
        <div className="card p-12 text-center">
          <FolderOpen className="w-16 h-16 mx-auto mb-4 text-gray-300" />
          <h3 className="text-lg font-medium text-gray-900 dark:text-white mb-2">No Workspace Open</h3>
          <p className="text-gray-500 mb-6">Create a new workspace or open an existing one</p>
        </div>
      )}

      {/* Create Modal */}
      <Modal isOpen={showCreateModal} onClose={() => setShowCreateModal(false)} title="Create New Workspace">
        <div className="space-y-4">
          <div>
            <label className="label">Workspace Name</label>
            <input
              type="text"
              value={workspaceName}
              onChange={(e) => setWorkspaceName(e.target.value)}
              placeholder="e.g., Research Project 2024"
              className="input"
            />
          </div>
          {error && (
            <div className="p-3 bg-red-50 dark:bg-red-900/30 border border-red-300 dark:border-red-700 rounded-lg text-red-700 dark:text-red-300 text-sm">
              {error}
            </div>
          )}
          {generatedKey && (
            <div className="p-3 bg-green-50 dark:bg-green-900/30 border border-green-300 dark:border-green-700 rounded-lg">
              <p className="text-sm font-bold text-green-700 dark:text-green-300 mb-1">Save this key!</p>
              <code className="text-xs break-all">{generatedKey}</code>
            </div>
          )}
          {workspacePath && (
            <p className="text-xs text-gray-500">Path: {workspacePath}</p>
          )}
          <div className="flex gap-3 justify-end">
            <button onClick={() => setShowCreateModal(false)} className="btn btn-secondary">Cancel</button>
            <button onClick={createWorkspace} disabled={isLoading} className="btn btn-primary">
              {isLoading ? 'Creating...' : 'Create'}
            </button>
          </div>
        </div>
      </Modal>

      {/* Open Modal */}
      <Modal isOpen={showOpenModal} onClose={() => setShowOpenModal(false)} title="Open Workspace">
        <div className="space-y-4">
          <div>
            <label className="label">Secret Key</label>
            <input
              type="password"
              value={secretKey}
              onChange={(e) => setSecretKey(e.target.value)}
              placeholder="Enter workspace secret key"
              className="input font-mono"
            />
          </div>
          <div className="flex gap-3 justify-end">
            <button onClick={() => setShowOpenModal(false)} className="btn btn-secondary">Cancel</button>
            <button onClick={openWorkspace} className="btn btn-primary">Open</button>
          </div>
        </div>
      </Modal>
    </div>
  )
}
