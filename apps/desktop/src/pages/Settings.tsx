import { useState } from 'react'
import { Settings as SettingsIcon, Folder, Shield, Info } from 'lucide-react'

export default function Settings() {
  const [databankPath, setDatabankPath] = useState('databank')
  const [defaultCompress, setDefaultCompress] = useState(true)
  const [defaultDna2bit, setDefaultDna2bit] = useState(true)
  const [autoBackup, setAutoBackup] = useState(true)

  return (
    <div className="max-w-3xl mx-auto space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
          <SettingsIcon className="w-7 h-7 text-gray-500" />
          Settings
        </h1>
        <p className="text-gray-500 dark:text-gray-400 mt-1">
          Configure DNASSF preferences
        </p>
      </div>

      {/* Storage Settings */}
      <div className="card p-6">
        <h2 className="font-semibold text-gray-900 dark:text-white mb-4 flex items-center gap-2">
          <Folder className="w-5 h-5" /> Storage
        </h2>
        <div className="space-y-4">
          <div>
            <label className="label">Databank Location</label>
            <div className="flex gap-2">
              <input
                type="text"
                value={databankPath}
                onChange={(e) => setDatabankPath(e.target.value)}
                className="input flex-1"
              />
              <button className="btn btn-secondary">Browse</button>
            </div>
          </div>
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={autoBackup}
              onChange={(e) => setAutoBackup(e.target.checked)}
              className="w-5 h-5 rounded border-gray-300 text-primary-600"
            />
            <div>
              <p className="font-medium text-gray-900 dark:text-white">Auto-backup to databank</p>
              <p className="text-sm text-gray-500">Automatically copy encrypted files to databank</p>
            </div>
          </label>
        </div>
      </div>

      {/* Encryption Defaults */}
      <div className="card p-6">
        <h2 className="font-semibold text-gray-900 dark:text-white mb-4 flex items-center gap-2">
          <Shield className="w-5 h-5" /> Encryption Defaults
        </h2>
        <div className="space-y-4">
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={defaultCompress}
              onChange={(e) => setDefaultCompress(e.target.checked)}
              className="w-5 h-5 rounded border-gray-300 text-primary-600"
            />
            <div>
              <p className="font-medium text-gray-900 dark:text-white">Enable compression by default</p>
              <p className="text-sm text-gray-500">Use Zlib compression for new encryptions</p>
            </div>
          </label>
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={defaultDna2bit}
              onChange={(e) => setDefaultDna2bit(e.target.checked)}
              className="w-5 h-5 rounded border-gray-300 text-primary-600"
            />
            <div>
              <p className="font-medium text-gray-900 dark:text-white">Enable DNA 2-bit encoding by default</p>
              <p className="text-sm text-gray-500">Pack DNA bases to 25% of original size</p>
            </div>
          </label>
        </div>
      </div>

      {/* About */}
      <div className="card p-6">
        <h2 className="font-semibold text-gray-900 dark:text-white mb-4 flex items-center gap-2">
          <Info className="w-5 h-5" /> About
        </h2>
        <div className="space-y-2 text-sm">
          <p><strong>DNASSF Desktop</strong> v0.1.0</p>
          <p className="text-gray-500">Secure DNA Sequence Storage & Transport</p>
          <div className="pt-4 border-t border-gray-200 dark:border-gray-700 mt-4">
            <p className="text-gray-500">Encryption: AES-256-GCM</p>
            <p className="text-gray-500">Key Exchange: X25519 (Curve25519)</p>
            <p className="text-gray-500">Key Derivation: HKDF-SHA256</p>
          </div>
          <p className="text-gray-400 pt-4">© 2024 BioPiracy Team</p>
        </div>
      </div>

      {/* Save Button */}
      <button className="btn btn-primary w-full">Save Settings</button>
    </div>
  )
}
