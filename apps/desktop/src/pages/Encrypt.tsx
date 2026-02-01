import { useState } from 'react'
import { Lock, Settings2, CheckCircle, AlertCircle, FolderOpen } from 'lucide-react'
import DropZone from '../components/DropZone'
import ProgressBar from '../components/ProgressBar'
import EncryptionFlow from '../components/EncryptionFlow'
import { cn } from '../lib/utils'

interface EncryptResult {
  outputPath: string
  fingerprint: string
  secretKey: string | null
  size: number
}

export default function Encrypt() {
  const [inputFile, setInputFile] = useState('')
  const [outputPath, setOutputPath] = useState('')
  const [compress, setCompress] = useState(true)
  const [dna2bit, setDna2bit] = useState(true)
  const [recipientPub, setRecipientPub] = useState('')
  const [fileId, setFileId] = useState('')
  const [notes, setNotes] = useState('')

  const [isEncrypting, setIsEncrypting] = useState(false)
  const [progress, setProgress] = useState(0)
  const [currentStep, setCurrentStep] = useState(-1)
  const [result, setResult] = useState<EncryptResult | null>(null)
  const [error, setError] = useState('')

  const handleEncrypt = async () => {
    if (!inputFile) {
      setError('Please select a file to encrypt')
      return
    }

    setIsEncrypting(true)
    setError('')
    setResult(null)
    setProgress(0)
    setCurrentStep(0)

    try {
      // Show progress animation
      const steps = [
        { step: 0, progress: 20, delay: 300 },  // Read file
        { step: 1, progress: 40, delay: 200 },  // Compress
        { step: 2, progress: 60, delay: 200 },  // 2-bit pack
        { step: 3, progress: 80, delay: 300 },  // Encrypt
      ]

      for (const s of steps) {
        if (!compress && s.step === 1) continue
        if (!dna2bit && s.step === 2) continue
        setCurrentStep(s.step)
        await new Promise(r => setTimeout(r, s.delay))
        setProgress(s.progress)
      }

      // Call actual Rust backend
      const { invoke } = await import('@tauri-apps/api/tauri')
      const encryptResult = await invoke<EncryptResult>('encrypt_file', {
        options: {
          inputPath: inputFile,
          outputPath: outputPath || null,
          recipientPub: recipientPub || null,
          compress,
          dna2bit,
          fileId: fileId || null,
          notes: notes || null,
        }
      })

      setProgress(100)
      setCurrentStep(4)
      console.log('Encryption result:', encryptResult)
      setResult(encryptResult)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setIsEncrypting(false)
    }
  }

  const resetForm = () => {
    setInputFile('')
    setOutputPath('')
    setResult(null)
    setError('')
    setProgress(0)
    setCurrentStep(-1)
  }

  const handleChooseOutput = async () => {
    try {
      const { save } = await import('@tauri-apps/api/dialog')
      const defaultName = inputFile ? inputFile.split(/[/\\]/).pop()?.replace(/\.[^.]+$/, '.dnassf') : 'encrypted.dnassf'
      const selected = await save({
        defaultPath: defaultName,
        filters: [{ name: 'DNASSF Encrypted', extensions: ['dnassf'] }]
      })
      if (selected) {
        setOutputPath(selected)
      }
    } catch (err) {
      console.error('Save dialog error:', err)
    }
  }

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
          <Lock className="w-7 h-7 text-primary-500" />
          Encrypt DNA File
        </h1>
        <p className="text-gray-500 dark:text-gray-400 mt-1">
          Secure your DNA sequences with AES-256-GCM encryption
        </p>
      </div>

      {result ? (
        /* Success Result - Simplified to avoid crashes */
        <div className="card p-6 space-y-4">
          <div className="flex items-center gap-3 text-green-600 dark:text-green-400">
            <CheckCircle className="w-6 h-6" />
            <h2 className="text-lg font-semibold">Encryption Successful!</h2>
          </div>

          <div className="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-4 space-y-2">
            <p><strong>Output:</strong> {String(result.outputPath || 'encrypted.dnassf')}</p>
            <p><strong>Size:</strong> {String(result.size || 0)} bytes</p>
            <p><strong>Fingerprint:</strong> {String(result.fingerprint || 'N/A')}</p>
          </div>

          {result.secretKey && (
            <div className="p-4 bg-red-50 dark:bg-red-900/30 border border-red-300 dark:border-red-700 rounded-lg">
              <p className="text-sm font-bold text-red-700 dark:text-red-300 mb-2">
                ⚠️ SAVE THIS KEY - You need it to decrypt!
              </p>
              <div className="bg-white dark:bg-gray-800 rounded p-2 font-mono text-sm break-all">
                {result.secretKey}
              </div>
            </div>
          )}

          <button onClick={resetForm} className="btn btn-primary w-full">
            Encrypt Another File
          </button>
        </div>
      ) : (
        /* Encryption Form */
        <>
          {/* File Drop Zone */}
          <div className="card p-6">
            <h2 className="font-semibold text-gray-900 dark:text-white mb-4">
              Select File
            </h2>
            <DropZone
              onFileSelect={setInputFile}
              selectedFile={inputFile}
              accept={['.fasta', '.fa', '.fastq', '.fq', '.gb', '.gbk', '.txt']}
            />

            {/* Output Path Selection */}
            <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
              <label className="label">Output Location (optional)</label>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={outputPath}
                  onChange={(e) => setOutputPath(e.target.value)}
                  placeholder="Default: same folder as input file"
                  className="input flex-1"
                  readOnly
                />
                <button
                  onClick={handleChooseOutput}
                  className="btn btn-secondary flex items-center gap-2"
                >
                  <FolderOpen className="w-4 h-4" />
                  Browse
                </button>
              </div>
              {outputPath && (
                <p className="text-xs text-gray-500 mt-1 truncate">{outputPath}</p>
              )}
            </div>
          </div>

          {/* Options */}
          <div className="card p-6">
            <h2 className="font-semibold text-gray-900 dark:text-white mb-4 flex items-center gap-2">
              <Settings2 className="w-5 h-5" />
              Encryption Options
            </h2>

            <div className="grid grid-cols-2 gap-6">
              <div className="space-y-4">
                <label className="flex items-center gap-3 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={compress}
                    onChange={(e) => setCompress(e.target.checked)}
                    className="w-5 h-5 rounded border-gray-300 text-primary-600 focus:ring-primary-500"
                  />
                  <div>
                    <p className="font-medium text-gray-900 dark:text-white">Compression</p>
                    <p className="text-sm text-gray-500">Reduce file size with Zlib</p>
                  </div>
                </label>

                <label className="flex items-center gap-3 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={dna2bit}
                    onChange={(e) => setDna2bit(e.target.checked)}
                    className="w-5 h-5 rounded border-gray-300 text-primary-600 focus:ring-primary-500"
                  />
                  <div>
                    <p className="font-medium text-gray-900 dark:text-white">DNA 2-bit Encoding</p>
                    <p className="text-sm text-gray-500">Pack bases to 25% size</p>
                  </div>
                </label>
              </div>

              <div className="space-y-4">
                <div>
                  <label className="label">File ID (optional)</label>
                  <input
                    type="text"
                    value={fileId}
                    onChange={(e) => setFileId(e.target.value)}
                    placeholder="e.g., SAMPLE-001"
                    className="input"
                  />
                </div>

                <div>
                  <label className="label">Notes (optional)</label>
                  <input
                    type="text"
                    value={notes}
                    onChange={(e) => setNotes(e.target.value)}
                    placeholder="e.g., Patient sample from 2024"
                    className="input"
                  />
                </div>
              </div>
            </div>

            <div className="mt-6">
              <label className="label">Recipient Public Key (optional - for sharing)</label>
              <input
                type="text"
                value={recipientPub}
                onChange={(e) => setRecipientPub(e.target.value)}
                placeholder="age1qqq... or X25519 hex public key"
                className="input font-mono text-sm"
              />
              <p className="text-xs text-gray-500 mt-1">
                Leave empty to generate a new keypair
              </p>
            </div>
          </div>

          {/* Encryption Flow Visualization */}
          {isEncrypting && (
            <EncryptionFlow
              currentStep={currentStep}
              compress={compress}
              dna2bit={dna2bit}
            />
          )}

          {/* Progress */}
          {isEncrypting && (
            <div className="card p-6">
              <ProgressBar
                progress={progress}
                label="Encrypting..."
              />
            </div>
          )}

          {/* Error */}
          {error && (
            <div className="card p-4 bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800">
              <div className="flex items-center gap-3 text-red-600 dark:text-red-400">
                <AlertCircle className="w-5 h-5" />
                <p>{error}</p>
              </div>
            </div>
          )}

          {/* Encrypt Button */}
          <button
            onClick={handleEncrypt}
            disabled={!inputFile || isEncrypting}
            className={cn(
              'btn btn-primary w-full py-3 text-lg',
              (!inputFile || isEncrypting) && 'opacity-50 cursor-not-allowed'
            )}
          >
            {isEncrypting ? 'Encrypting...' : 'Encrypt File'}
          </button>
        </>
      )}
    </div>
  )
}
