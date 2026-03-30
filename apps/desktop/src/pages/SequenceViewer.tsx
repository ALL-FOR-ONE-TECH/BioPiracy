import { useState, useMemo } from 'react'
import { Eye, BarChart3 } from 'lucide-react'
import DropZone from '../components/DropZone'
import DNASequence from '../components/DNASequence'
import BaseChart from '../components/BaseChart'
import { countBases, calculateGCContent, formatBytes } from '../lib/utils'

const mockSequence = `ATGCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCG
ATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATCGATC
GCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCT
AGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGCTAGC
TACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTAC
GTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTACGTA`.replace(/\n/g, '')

export default function SequenceViewer() {
  const [sequence, setSequence] = useState(mockSequence)
  const [inputFile, setInputFile] = useState('')
  const [chartType, setChartType] = useState<'pie' | 'bar'>('pie')

  const stats = useMemo(() => {
    const clean = sequence.replace(/[^ACGTN]/gi, '').toUpperCase()
    return {
      length: clean.length,
      gcContent: calculateGCContent(clean),
      counts: countBases(clean),
    }
  }, [sequence])

  const handleFileSelect = async (path: string) => {
    setInputFile(path)
    // Mock - will read file content via Tauri
    // For now, just use mock sequence
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
          <Eye className="w-7 h-7 text-cyan-500" />
          Sequence Viewer
        </h1>
        <p className="text-gray-500 dark:text-gray-400 mt-1">
          View and analyze DNA sequences
        </p>
      </div>

      {/* File Input */}
      <div className="card p-6">
        <h2 className="font-semibold text-gray-900 dark:text-white mb-4">Load Sequence</h2>
        <DropZone 
          onFileSelect={handleFileSelect}
          selectedFile={inputFile}
          accept={['.fasta', '.fa', '.txt']}
          label="Drop FASTA file or paste sequence below"
        />
        <div className="mt-4">
          <label className="label">Or paste sequence directly</label>
          <textarea
            value={sequence}
            onChange={(e) => setSequence(e.target.value)}
            placeholder="ATGCGATCG..."
            className="input h-24 font-mono text-sm"
          />
        </div>
      </div>

      {/* Stats */}
      <div className="grid grid-cols-4 gap-4">
        <div className="card p-4">
          <p className="text-sm text-gray-500 dark:text-gray-400">Length</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-white">
            {stats.length.toLocaleString()} <span className="text-sm font-normal">bp</span>
          </p>
        </div>
        <div className="card p-4">
          <p className="text-sm text-gray-500 dark:text-gray-400">GC Content</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-white">
            {stats.gcContent.toFixed(1)}%
          </p>
        </div>
        <div className="card p-4">
          <p className="text-sm text-gray-500 dark:text-gray-400">AT Content</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-white">
            {(100 - stats.gcContent).toFixed(1)}%
          </p>
        </div>
        <div className="card p-4">
          <p className="text-sm text-gray-500 dark:text-gray-400">Storage (2-bit)</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-white">
            {formatBytes(Math.ceil(stats.length / 4))}
          </p>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-6">
        {/* Base Composition Chart */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-gray-900 dark:text-white flex items-center gap-2">
              <BarChart3 className="w-5 h-5" /> Base Composition
            </h3>
            <div className="flex gap-2">
              <button
                onClick={() => setChartType('pie')}
                className={`px-3 py-1 text-sm rounded ${chartType === 'pie' ? 'bg-primary-100 text-primary-700' : 'text-gray-500'}`}
              >
                Pie
              </button>
              <button
                onClick={() => setChartType('bar')}
                className={`px-3 py-1 text-sm rounded ${chartType === 'bar' ? 'bg-primary-100 text-primary-700' : 'text-gray-500'}`}
              >
                Bar
              </button>
            </div>
          </div>
          <BaseChart counts={stats.counts} type={chartType} />
        </div>

        {/* Base Counts */}
        <div className="card p-6">
          <h3 className="font-semibold text-gray-900 dark:text-white mb-4">Base Counts</h3>
          <div className="space-y-3">
            {Object.entries(stats.counts).map(([base, count]) => (
              <div key={base} className="flex items-center justify-between">
                <div className="flex items-center gap-3">
                  <span className={`w-8 h-8 rounded flex items-center justify-center font-bold text-white ${
                    base === 'A' ? 'bg-dna-a' :
                    base === 'T' ? 'bg-dna-t' :
                    base === 'G' ? 'bg-dna-g' :
                    base === 'C' ? 'bg-dna-c' : 'bg-gray-400'
                  }`}>
                    {base}
                  </span>
                  <span className="text-gray-600 dark:text-gray-400">
                    {base === 'A' ? 'Adenine' :
                     base === 'T' ? 'Thymine' :
                     base === 'G' ? 'Guanine' :
                     base === 'C' ? 'Cytosine' : 'Other'}
                  </span>
                </div>
                <div className="text-right">
                  <span className="font-medium text-gray-900 dark:text-white">{count.toLocaleString()}</span>
                  <span className="text-gray-500 ml-2">
                    ({((count / stats.length) * 100).toFixed(1)}%)
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Sequence Display */}
      <div className="card p-6">
        <h3 className="font-semibold text-gray-900 dark:text-white mb-4">Sequence Preview</h3>
        <DNASequence sequence={sequence} maxLength={600} />
      </div>
    </div>
  )
}
