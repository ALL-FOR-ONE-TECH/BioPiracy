import { useState } from 'react'
import { Key, Plus, Trash2, Download } from 'lucide-react'
import KeyDisplay from '../components/KeyDisplay'
import Modal from '../components/Modal'
import { formatDate } from '../lib/utils'

interface KeyPair {
  id: string
  name: string
  publicKey: string
  secretKey: string
  fingerprint: string
  createdAt: string
}

interface BackendKeyPair {
  public_key: string
  secret_key: string
  fingerprint: string
}

export default function KeyManager() {
  const [keys, setKeys] = useState<KeyPair[]>([])
  const [showNewKeyModal, setShowNewKeyModal] = useState(false)
  const [newKeyName, setNewKeyName] = useState('')
  const [selectedKey, setSelectedKey] = useState<KeyPair | null>(null)
  const [isGenerating, setIsGenerating] = useState(false)
  const [error, setError] = useState('')

  const generateNewKey = async () => {
    setIsGenerating(true)
    setError('')
    try {
      // Call real Rust backend for cryptographic key generation
      const { invoke } = await import('@tauri-apps/api/tauri')
      const backendKey = await invoke<BackendKeyPair>('generate_keypair')

      const newKey: KeyPair = {
        id: Date.now().toString(),
        name: newKeyName || `Key ${keys.length + 1}`,
        publicKey: backendKey.public_key,
        secretKey: backendKey.secret_key,
        fingerprint: backendKey.fingerprint,
        createdAt: new Date().toISOString(),
      }
      setKeys([...keys, newKey])
      setShowNewKeyModal(false)
      setNewKeyName('')
      setSelectedKey(newKey)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setIsGenerating(false)
    }
  }

  const deleteKey = (id: string) => {
    setKeys(keys.filter(k => k.id !== id))
    if (selectedKey?.id === id) setSelectedKey(null)
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
            <Key className="w-7 h-7 text-amber-500" />
            Key Manager
          </h1>
          <p className="text-gray-500 dark:text-gray-400 mt-1">
            Manage your X25519 encryption keypairs
          </p>
        </div>
        <button onClick={() => setShowNewKeyModal(true)} className="btn btn-primary flex items-center gap-2">
          <Plus className="w-4 h-4" /> Generate New Key
        </button>
      </div>

      <div className="grid grid-cols-3 gap-6">
        {/* Key List */}
        <div className="col-span-1 space-y-3">
          {keys.map(key => (
            <div
              key={key.id}
              onClick={() => setSelectedKey(key)}
              className={`card p-4 cursor-pointer transition-all ${selectedKey?.id === key.id
                ? 'ring-2 ring-primary-500 bg-primary-50 dark:bg-primary-900/20'
                : 'hover:shadow-md'
                }`}
            >
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium text-gray-900 dark:text-white">{key.name}</p>
                  <p className="text-xs text-gray-500 font-mono">{key.fingerprint}</p>
                </div>
                <Key className="w-5 h-5 text-gray-400" />
              </div>
              <p className="text-xs text-gray-400 mt-2">{formatDate(key.createdAt)}</p>
            </div>
          ))}
        </div>

        {/* Key Details */}
        <div className="col-span-2">
          {selectedKey ? (
            <div className="card p-6 space-y-6">
              <div className="flex items-center justify-between">
                <h2 className="text-xl font-semibold text-gray-900 dark:text-white">
                  {selectedKey.name}
                </h2>
                <div className="flex gap-2">
                  <button className="btn btn-secondary flex items-center gap-2">
                    <Download className="w-4 h-4" /> Export
                  </button>
                  <button
                    onClick={() => deleteKey(selectedKey.id)}
                    className="btn btn-danger flex items-center gap-2"
                  >
                    <Trash2 className="w-4 h-4" /> Delete
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-4 p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg">
                <div>
                  <p className="text-sm text-gray-500">Fingerprint</p>
                  <p className="font-mono text-gray-900 dark:text-white">{selectedKey.fingerprint}</p>
                </div>
                <div>
                  <p className="text-sm text-gray-500">Created</p>
                  <p className="text-gray-900 dark:text-white">{formatDate(selectedKey.createdAt)}</p>
                </div>
              </div>

              <KeyDisplay label="Public Key (Share this)" value={selectedKey.publicKey} />
              <KeyDisplay label="Secret Key (Keep private!)" value={selectedKey.secretKey} isSecret />

              <div className="p-4 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-lg">
                <p className="text-sm text-amber-800 dark:text-amber-200">
                  <strong>Security:</strong> Never share your secret key. Only share the public key with people who need to encrypt files for you.
                </p>
              </div>
            </div>
          ) : (
            <div className="card p-12 text-center text-gray-500">
              <Key className="w-12 h-12 mx-auto mb-4 text-gray-300" />
              <p>Select a key to view details</p>
            </div>
          )}
        </div>
      </div>

      {/* New Key Modal */}
      <Modal isOpen={showNewKeyModal} onClose={() => setShowNewKeyModal(false)} title="Generate New Keypair">
        <div className="space-y-4">
          <div>
            <label className="label">Key Name</label>
            <input
              type="text"
              value={newKeyName}
              onChange={(e) => setNewKeyName(e.target.value)}
              placeholder="e.g., Work Key, Lab Key"
              className="input"
            />
          </div>
          {error && (
            <div className="p-3 bg-red-50 dark:bg-red-900/30 border border-red-300 dark:border-red-700 rounded-lg text-red-700 dark:text-red-300 text-sm">
              {error}
            </div>
          )}
          <div className="flex gap-3 justify-end">
            <button onClick={() => setShowNewKeyModal(false)} className="btn btn-secondary">Cancel</button>
            <button onClick={generateNewKey} disabled={isGenerating} className="btn btn-primary">
              {isGenerating ? 'Generating...' : 'Generate'}
            </button>
          </div>
        </div>
      </Modal>
    </div>
  )
}
