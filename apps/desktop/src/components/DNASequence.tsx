import { useMemo } from 'react'
import { cn, getBaseColor } from '../lib/utils'

interface DNASequenceProps {
  sequence: string
  maxLength?: number
  showLineNumbers?: boolean
  className?: string
}

export default function DNASequence({ 
  sequence, 
  maxLength = 1000,
  showLineNumbers = true,
  className 
}: DNASequenceProps) {
  const displaySequence = useMemo(() => {
    const clean = sequence.replace(/[^ACGTN]/gi, '').toUpperCase()
    return clean.slice(0, maxLength)
  }, [sequence, maxLength])

  const lines = useMemo(() => {
    const lineLength = 60
    const result: string[] = []
    for (let i = 0; i < displaySequence.length; i += lineLength) {
      result.push(displaySequence.slice(i, i + lineLength))
    }
    return result
  }, [displaySequence])

  return (
    <div className={cn('font-mono text-sm overflow-auto', className)}>
      <div className="bg-gray-50 dark:bg-gray-900 rounded-lg p-4">
        {lines.map((line, lineIndex) => (
          <div key={lineIndex} className="flex">
            {showLineNumbers && (
              <span className="w-12 text-right pr-4 text-gray-400 select-none">
                {(lineIndex * 60 + 1).toString().padStart(5, ' ')}
              </span>
            )}
            <span className="dna-sequence">
              {line.split('').map((base, i) => (
                <span key={i} className={getBaseColor(base)}>
                  {base}
                </span>
              ))}
            </span>
          </div>
        ))}
        {sequence.length > maxLength && (
          <div className="text-gray-400 mt-2 text-center">
            ... and {sequence.length - maxLength} more bases
          </div>
        )}
      </div>
    </div>
  )
}
