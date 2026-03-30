import { useState } from 'react'
import { Copy, Check, Eye, EyeOff } from 'lucide-react'
import { cn } from '../lib/utils'

interface KeyDisplayProps {
  label: string
  value: string
  isSecret?: boolean
  className?: string
}

export default function KeyDisplay({ label, value, isSecret = false, className }: KeyDisplayProps) {
  const [copied, setCopied] = useState(false)
  const [visible, setVisible] = useState(!isSecret)

  const copyToClipboard = async () => {
    await navigator.clipboard.writeText(value)
    setCopied(true)
    setTimeout(() => setCopied(false), 2000)
  }

  return (
    <div className={cn('space-y-2', className)}>
      <label className="label">{label}</label>
      <div className="flex items-center gap-2">
        <div className="flex-1 px-4 py-2 bg-gray-100 dark:bg-gray-700 rounded-lg font-mono text-sm overflow-hidden">
          {visible ? (
            <span className="text-gray-900 dark:text-gray-100 break-all">
              {value}
            </span>
          ) : (
            <span className="text-gray-500">
              {'•'.repeat(Math.min(32, value.length))}
            </span>
          )}
        </div>
        
        {isSecret && (
          <button
            onClick={() => setVisible(!visible)}
            className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
            title={visible ? 'Hide' : 'Show'}
          >
            {visible ? (
              <EyeOff className="w-5 h-5 text-gray-500" />
            ) : (
              <Eye className="w-5 h-5 text-gray-500" />
            )}
          </button>
        )}
        
        <button
          onClick={copyToClipboard}
          className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
          title="Copy to clipboard"
        >
          {copied ? (
            <Check className="w-5 h-5 text-green-500" />
          ) : (
            <Copy className="w-5 h-5 text-gray-500" />
          )}
        </button>
      </div>
    </div>
  )
}
