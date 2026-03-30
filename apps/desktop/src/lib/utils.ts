import { clsx, type ClassValue } from 'clsx'
import { twMerge } from 'tailwind-merge'

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(2))} ${sizes[i]}`
}

export function formatDate(date: string | Date): string {
  const d = new Date(date)
  return d.toLocaleDateString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  })
}

export function truncateMiddle(str: string, maxLen: number = 20): string {
  if (str.length <= maxLen) return str
  const half = Math.floor((maxLen - 3) / 2)
  return `${str.slice(0, half)}...${str.slice(-half)}`
}

export function calculateGCContent(sequence: string): number {
  const gc = (sequence.match(/[GC]/gi) || []).length
  return sequence.length > 0 ? (gc / sequence.length) * 100 : 0
}

export function getBaseColor(base: string): string {
  switch (base.toUpperCase()) {
    case 'A': return 'text-dna-a'
    case 'T': return 'text-dna-t'
    case 'G': return 'text-dna-g'
    case 'C': return 'text-dna-c'
    default: return 'text-gray-500'
  }
}

export function countBases(sequence: string): Record<string, number> {
  const counts: Record<string, number> = { A: 0, T: 0, G: 0, C: 0, Other: 0 }
  for (const base of sequence.toUpperCase()) {
    if (base in counts) {
      counts[base]++
    } else if (base !== '\n' && base !== ' ') {
      counts.Other++
    }
  }
  return counts
}
