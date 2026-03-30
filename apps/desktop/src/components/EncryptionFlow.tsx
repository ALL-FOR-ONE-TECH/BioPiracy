import { cn } from '../lib/utils'
import { FileText, Minimize2, Binary, Lock, FileOutput } from 'lucide-react'

interface EncryptionFlowProps {
  currentStep: number
  compress: boolean
  dna2bit: boolean
}

const steps = [
  { icon: FileText, label: 'Input', description: 'Read file' },
  { icon: Minimize2, label: 'Compress', description: 'Zlib compression' },
  { icon: Binary, label: '2-bit Pack', description: 'DNA encoding' },
  { icon: Lock, label: 'Encrypt', description: 'AES-256-GCM' },
  { icon: FileOutput, label: 'Output', description: '.dnassf file' },
]

export default function EncryptionFlow({ currentStep, compress, dna2bit }: EncryptionFlowProps) {
  // Filter steps based on options
  const activeSteps = steps.filter((_, index) => {
    if (index === 1 && !compress) return false
    if (index === 2 && !dna2bit) return false
    return true
  })

  return (
    <div className="card p-6">
      <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-4">
        Encryption Pipeline
      </h3>
      
      <div className="flex items-center justify-between">
        {activeSteps.map((step, index) => {
          const Icon = step.icon
          const isActive = index === currentStep
          const isComplete = index < currentStep
          
          return (
            <div key={step.label} className="flex items-center">
              <div className="flex flex-col items-center">
                <div
                  className={cn(
                    'w-12 h-12 rounded-full flex items-center justify-center transition-all duration-300',
                    isComplete && 'bg-primary-500 text-white',
                    isActive && 'bg-primary-100 dark:bg-primary-900 text-primary-600 dark:text-primary-400 ring-4 ring-primary-200 dark:ring-primary-800',
                    !isComplete && !isActive && 'bg-gray-100 dark:bg-gray-700 text-gray-400'
                  )}
                >
                  <Icon className="w-5 h-5" />
                </div>
                <span className={cn(
                  'text-xs mt-2 font-medium',
                  isActive ? 'text-primary-600 dark:text-primary-400' : 'text-gray-500'
                )}>
                  {step.label}
                </span>
                <span className="text-xs text-gray-400">{step.description}</span>
              </div>
              
              {index < activeSteps.length - 1 && (
                <div className={cn(
                  'w-12 h-0.5 mx-2',
                  index < currentStep ? 'bg-primary-500' : 'bg-gray-200 dark:bg-gray-700'
                )} />
              )}
            </div>
          )
        })}
      </div>
    </div>
  )
}
