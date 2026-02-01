import { useState } from 'react'
import { Unlock, CheckCircle, AlertCircle, Eye, FolderOpen } from 'lucide-react'
import DropZone from '../components/DropZone'
import ProgressBar from '../components/ProgressBar'
import { cn, formatBytes } from '../lib/utils'

interface DecryptResult {
  outputPath: string
  originalSize: number
  format: string
}

export default function Decrypt() {
  const [inputFile, setInputFile] = useState('')
  const [outputPath, setOutputPath] = useState('')
  const [secretKey, setSecretKey] = useState('')
  const [outputFormat, setOutputFormat] = useState('fasta')

  const [isDecrypting, setIsDecrypting] = useState(false)
  const [progress, setProgress] = useState(0)
  const [result, setResult] = useState<DecryptResult | null>(null)
  const [error, setError] = useState('')
  const [fileInfo, setFileInfo] = useState<Record<string, unknown> | null>(null)

  const handleInspect = async () => {
    if (!inputFile) return
    try {
      const { invoke } = await import('@tauri-apps/api/tauri')
      const info = await invoke<Record<string, unknown>>('inspect_file', { path: inputFile })
      setFileInfo(info)
    } catch (err) {
      setError(String(err))
    }
  }

  const handleDecrypt = async () => {
    if (!inputFile || !secretKey) {
      setError('Please select a file and enter the secret key')
      return
    }

    setIsDecrypting(true)
    setError('')
    setResult(null)
    setProgress(0)

    try {
      // Show progress animation
      for (let i = 0; i <= 80; i += 20) {
        await new Promise(r => setTimeout(r, 150))
        setProgress(i)
      }

      // Call actual Rust backend
      const { invoke } = await import('@tauri-apps/api/tauri')
      const resultPath = await invoke<string>('decrypt_file', {
        options: {
          inputPath: inputFile,
          outputPath: outputPath || null,
          secretKey: secretKey,
        }
      })

      setProgress(100)
      setResult({
        outputPath: resultPath,
        originalSize: 0, // Could be fetched from file stats
        format: outputFormat.toUpperCase(),
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setIsDecrypting(false)
    }
  }

  const resetForm = () => {
    setInputFile('')
    setOutputPath('')
    setSecretKey('')
    setResult(null)
    setError('')
    setProgress(0)
    setFileInfo(null)
  }

  const handleChooseOutput = async () => {
    try {
      const { save } = await import('@tauri-apps/api/dialog')
      const defaultName = inputFile ? inputFile.split(/[/\\]/).pop()?.replace('.dnassf', `.${outputFormat}`) : `decrypted.${outputFormat}`
      const selected = await save({
        defaultPath: defaultName,
        filters: [{ name: 'FASTA/FASTQ', extensions: [outputFormat] }]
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
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
          <Unlock className="w-7 h-7 text-blue-500" />
          Decrypt DNA File
        </h1>
        <p className="text-gray-500 dark:text-gray-400 mt-1">
          Decrypt and restore your encrypted DNA sequences
        </p>
      </div>

      {result ? (
        <div className="card p-6 space-y-6">
          <div className="flex items-center gap-3 text-green-600 dark:text-green-400">
            <CheckCircle className="w-8 h-8" />
            <div>
              <h2 className="text-xl font-semibold">Decryption Successful!</h2>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                Your file has been decrypted
              </p>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-4 p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg">
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Output File</p>
              <p className="font-medium text-gray-900 dark:text-white truncate">
                {result.outputPath.split(/[/\\]/).pop()}
              </p>
            </div>
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Original Size</p>
              <p className="font-medium text-gray-900 dark:text-white">
                {formatBytes(result.originalSize)}
              </p>
            </div>
            <div>
              <p className="text-sm text-gray-500 dark:text-gray-400">Format</p>
              <p className="font-medium text-gray-900 dark:text-white">{result.format}</p>
            </div>
          </div>

          <button onClick={resetForm} className="btn btn-primary w-full">
            Decrypt Another File
          </button>
        </div>
      ) : (
        <>
          <div className="card p-6">
            <h2 className="font-semibold text-gray-900 dark:text-white mb-4">
              Select Encrypted File
            </h2>
            <DropZone
              onFileSelect={(path) => { setInputFile(path); setFileInfo(null); }}
              selectedFile={inputFile}
              accept={['.dnassf']}
              label="Drop .dnassf file here"
            />
            {inputFile && (
              <button onClick={handleInspect} className="btn btn-secondary mt-4 flex items-center gap-2">
                <Eye className="w-4 h-4" /> Inspect File
              </button>
            )}
          </div>

          {fileInfo && (
            <div className="card p-6">
              <h2 className="font-semibold text-gray-900 dark:text-white mb-4">File Information</h2>
              <div className="grid grid-cols-2 gap-4 text-sm">
                {Object.entries(fileInfo).map(([key, value]) => (
                  <div key={key}>
                    <p className="text-gray-500 dark:text-gray-400">{key.replace(/_/g, ' ')}</p>
                    <p className="font-medium text-gray-900 dark:text-white break-all">
                      {typeof value === 'object' && value !== null
                        ? JSON.stringify(value)
                        : String(value)}
                    </p>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="card p-6 space-y-4">
            <h2 className="font-semibold text-gray-900 dark:text-white">Decryption Key</h2>
            <div>
              <label className="label">Secret Key</label>
              <input
                type="password"
                value={secretKey}
                onChange={(e) => setSecretKey(e.target.value)}
                placeholder="Enter 64-character hex secret key"
                className="input font-mono"
              />
            </div>
            <div>
              <label className="label">Output Format</label>
              <select
                value={outputFormat}
                onChange={(e) => setOutputFormat(e.target.value)}
                className="input"
              >
                <option value="fasta">FASTA</option>
                <option value="fastq">FASTQ</option>
              </select>
            </div>
            <div>
              <label className="label">Output Location (optional)</label>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={outputPath}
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

          {isDecrypting && (
            <div className="card p-6">
              <ProgressBar progress={progress} label="Decrypting..." />
            </div>
          )}

          {error && (
            <div className="card p-4 bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800">
              <div className="flex items-center gap-3 text-red-600 dark:text-red-400">
                <AlertCircle className="w-5 h-5" />
                <p>{error}</p>
              </div>
            </div>
          )}

          <button
            onClick={handleDecrypt}
            disabled={!inputFile || !secretKey || isDecrypting}
            className={cn(
              'btn btn-primary w-full py-3 text-lg',
              (!inputFile || !secretKey || isDecrypting) && 'opacity-50 cursor-not-allowed'
            )}
          >
            {isDecrypting ? 'Decrypting...' : 'Decrypt File'}
          </button>
        </>
      )}
    </div>
  )
}
