import { useState, useCallback } from 'react'
import { Upload, File, X } from 'lucide-react'
import { cn } from '../lib/utils'

interface DropZoneProps {
  onFileSelect: (path: string) => void
  selectedFile?: string
  accept?: string[]
  label?: string
}

export default function DropZone({ 
  onFileSelect, 
  selectedFile, 
  accept = ['.fasta', '.fa', '.fastq', '.fq', '.gb', '.dnassf'],
  label = 'Drop file here or click to browse'
}: DropZoneProps) {
  const [isDragging, setIsDragging] = useState(false)

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setIsDragging(true)
  }, [])

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setIsDragging(false)
  }, [])

  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setIsDragging(false)
    
    const files = e.dataTransfer.files
    if (files.length > 0) {
      // In Tauri, we get the file path from the drop event
      const file = files[0]
      // @ts-ignore - Tauri adds path property
      const path = file.path || file.name
      onFileSelect(path)
    }
  }, [onFileSelect])

  const handleClick = async () => {
    // Import dynamically to avoid issues in non-Tauri environment
    try {
      const { open } = await import('@tauri-apps/api/dialog')
      const selected = await open({
        multiple: false,
        filters: [{
          name: 'DNA Files',
          extensions: accept.map(a => a.replace('.', ''))
        }]
      })
      if (selected && typeof selected === 'string') {
        onFileSelect(selected)
      }
    } catch (err) {
      // Fallback for development without Tauri
      console.log('File dialog not available:', err)
    }
  }

  const clearFile = (e: React.MouseEvent) => {
    e.stopPropagation()
    onFileSelect('')
  }

  return (
    <div
      onClick={handleClick}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      className={cn(
        'drop-zone p-8 cursor-pointer',
        isDragging && 'active',
        selectedFile && 'border-primary-500 bg-primary-50 dark:bg-primary-900/20'
      )}
    >
      {selectedFile ? (
        <div className="flex items-center justify-center gap-3">
          <File className="w-8 h-8 text-primary-500" />
          <div className="text-left">
            <p className="font-medium text-gray-900 dark:text-white">
              {selectedFile.split(/[/\\]/).pop()}
            </p>
            <p className="text-sm text-gray-500 dark:text-gray-400 truncate max-w-xs">
              {selectedFile}
            </p>
          </div>
          <button
            onClick={clearFile}
            className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded-full"
          >
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>
      ) : (
        <div className="text-center">
          <Upload className={cn(
            'w-12 h-12 mx-auto mb-4',
            isDragging ? 'text-primary-500' : 'text-gray-400'
          )} />
          <p className="text-gray-600 dark:text-gray-400">{label}</p>
          <p className="text-sm text-gray-400 dark:text-gray-500 mt-2">
            Supports: {accept.join(', ')}
          </p>
        </div>
      )}
    </div>
  )
}
