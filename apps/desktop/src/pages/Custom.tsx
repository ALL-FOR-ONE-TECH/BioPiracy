import { useState, useEffect, useRef } from 'react'
import { Lock, Unlock, Copy, Check, Sparkles, RotateCcw, Play, ArrowDown, ArrowUp } from 'lucide-react'

interface CharDnaMapping {
  char: string
  ascii: number
  dna: string
}

interface TextEncryptResult {
  encrypted: string
  key: string
  original: string
  dna_encoded: string
  char_mappings: CharDnaMapping[]
}

interface DecryptTextResult {
  decrypted: string
  dna_encoded: string
  char_mappings: CharDnaMapping[]
}

export default function Custom() {
  const [inputText, setInputText] = useState('')
  const [result, setResult] = useState<TextEncryptResult | null>(null)
  const [decryptResult, setDecryptResult] = useState<DecryptTextResult | null>(null)
  const [copied, setCopied] = useState<string | null>(null)

  // Encryption animation state
  const [isAnimating, setIsAnimating] = useState(false)
  const [currentCharIndex, setCurrentCharIndex] = useState(-1)
  const [showDnaForChar, setShowDnaForChar] = useState<number[]>([])
  const [animationPhase, setAnimationPhase] = useState<'idle' | 'char-to-dna' | 'encrypting' | 'encrypted'>('idle')
  const [pendingResult, setPendingResult] = useState<TextEncryptResult | null>(null)

  // Decryption animation state
  const [isDecryptAnimating, setIsDecryptAnimating] = useState(false)
  const [decryptCharIndex, setDecryptCharIndex] = useState(-1)
  const [showCharForDna, setShowCharForDna] = useState<number[]>([])
  const [decryptPhase, setDecryptPhase] = useState<'idle' | 'decrypting' | 'dna-to-char' | 'done'>('idle')
  const [pendingDecrypt, setPendingDecrypt] = useState<DecryptTextResult | null>(null)

  const animationRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const decryptAnimationRef = useRef<ReturnType<typeof setTimeout> | null>(null)

  // ==================== ENCRYPTION ====================
  const handleEncryptWithAnimation = async () => {
    if (!inputText.trim()) return

    setIsAnimating(true)
    setAnimationPhase('encrypting')
    setDecryptResult(null)
    setDecryptPhase('idle')

    try {
      const { invoke } = await import('@tauri-apps/api/tauri')
      const res = await invoke<TextEncryptResult>('encrypt_text', { text: inputText })
      setPendingResult(res)
      setAnimationPhase('char-to-dna')
      setCurrentCharIndex(0)
      setShowDnaForChar([])
      setResult(null)
    } catch (err) {
      console.error('Encryption failed:', err)
      setIsAnimating(false)
      setAnimationPhase('idle')
    }
  }

  // Encryption animation effect
  useEffect(() => {
    if (animationPhase === 'char-to-dna' && pendingResult && currentCharIndex >= 0) {
      if (currentCharIndex < pendingResult.char_mappings.length) {
        animationRef.current = setTimeout(() => {
          setShowDnaForChar(prev => [...prev, currentCharIndex])
          setTimeout(() => {
            setCurrentCharIndex(prev => prev + 1)
          }, 350)
        }, 150)
      } else {
        setTimeout(() => {
          setResult(pendingResult)
          setAnimationPhase('encrypted')
          setIsAnimating(false)
        }, 400)
      }
    }
    return () => { if (animationRef.current) clearTimeout(animationRef.current) }
  }, [currentCharIndex, animationPhase, pendingResult])

  // ==================== DECRYPTION ====================
  const handleDecryptWithAnimation = async () => {
    if (!result) return

    setIsDecryptAnimating(true)
    setDecryptPhase('decrypting')

    try {
      const { invoke } = await import('@tauri-apps/api/tauri')
      const res = await invoke<DecryptTextResult>('decrypt_text', {
        encrypted: result.encrypted,
        key: result.key
      })
      setPendingDecrypt(res)
      setDecryptPhase('dna-to-char')
      setDecryptCharIndex(0)
      setShowCharForDna([])
    } catch (err) {
      console.error('Decryption failed:', err)
      setIsDecryptAnimating(false)
      setDecryptPhase('idle')
    }
  }

  // Decryption animation effect (reverse: DNA -> char)
  useEffect(() => {
    if (decryptPhase === 'dna-to-char' && pendingDecrypt && decryptCharIndex >= 0) {
      if (decryptCharIndex < pendingDecrypt.char_mappings.length) {
        decryptAnimationRef.current = setTimeout(() => {
          setShowCharForDna(prev => [...prev, decryptCharIndex])
          setTimeout(() => {
            setDecryptCharIndex(prev => prev + 1)
          }, 350)
        }, 150)
      } else {
        setTimeout(() => {
          setDecryptResult(pendingDecrypt)
          setDecryptPhase('done')
          setIsDecryptAnimating(false)
        }, 400)
      }
    }
    return () => { if (decryptAnimationRef.current) clearTimeout(decryptAnimationRef.current) }
  }, [decryptCharIndex, decryptPhase, pendingDecrypt])

  const copyToClipboard = (text: string, label: string) => {
    navigator.clipboard.writeText(text)
    setCopied(label)
    setTimeout(() => setCopied(null), 2000)
  }

  const reset = () => {
    setInputText('')
    setResult(null)
    setPendingResult(null)
    setDecryptResult(null)
    setPendingDecrypt(null)
    setIsAnimating(false)
    setIsDecryptAnimating(false)
    setAnimationPhase('idle')
    setDecryptPhase('idle')
    setCurrentCharIndex(-1)
    setDecryptCharIndex(-1)
    setShowDnaForChar([])
    setShowCharForDna([])
    if (animationRef.current) clearTimeout(animationRef.current)
    if (decryptAnimationRef.current) clearTimeout(decryptAnimationRef.current)
  }

  const examples = ['Hello', 'DNA', 'BioPiracy', 'Secret']

  const getDnaColor = (base: string) => {
    switch (base) {
      case 'A': return 'text-green-500 bg-green-100 dark:bg-green-900/50'
      case 'C': return 'text-blue-500 bg-blue-100 dark:bg-blue-900/50'
      case 'G': return 'text-amber-500 bg-amber-100 dark:bg-amber-900/50'
      case 'T': return 'text-red-500 bg-red-100 dark:bg-red-900/50'
      default: return 'text-gray-500'
    }
  }

  const displayMappings = pendingResult?.char_mappings || result?.char_mappings || []
  const decryptMappings = pendingDecrypt?.char_mappings || decryptResult?.char_mappings || []

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
            <Sparkles className="w-7 h-7 text-emerald-500" />
            Custom Text Encryption
          </h1>
          <p className="text-gray-500 dark:text-gray-400 mt-1">
            Watch encryption & decryption with live DNA animation
          </p>
        </div>
        {(result || isAnimating || isDecryptAnimating) && (
          <button onClick={reset} className="flex items-center gap-2 px-4 py-2 text-gray-600 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors">
            <RotateCcw className="w-4 h-4" /> Reset
          </button>
        )}
      </div>

      {/* Input Section */}
      <div className="bg-white dark:bg-gray-800 rounded-2xl shadow-sm border border-gray-200 dark:border-gray-700 p-6">
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-3">Enter text to encrypt</label>
        <input
          type="text"
          value={inputText}
          onChange={(e) => !isAnimating && !isDecryptAnimating && setInputText(e.target.value)}
          placeholder="Type something... e.g., Hello"
          disabled={isAnimating || isDecryptAnimating}
          className="w-full px-4 py-3 rounded-xl border border-gray-300 dark:border-gray-600 bg-gray-50 dark:bg-gray-700 text-gray-900 dark:text-white placeholder-gray-400 focus:ring-2 focus:ring-emerald-500 focus:border-transparent text-xl font-mono disabled:opacity-50"
        />
        <div className="mt-3 flex flex-wrap gap-2">
          <span className="text-xs text-gray-500">Try:</span>
          {examples.map((ex) => (
            <button key={ex} onClick={() => !isAnimating && !isDecryptAnimating && setInputText(ex)} disabled={isAnimating || isDecryptAnimating}
              className="px-3 py-1 text-xs bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400 rounded-full hover:bg-emerald-100 dark:hover:bg-emerald-900/30 hover:text-emerald-700 dark:hover:text-emerald-400 transition-colors disabled:opacity-50">
              {ex}
            </button>
          ))}
        </div>
        <button onClick={handleEncryptWithAnimation} disabled={!inputText.trim() || isAnimating || isDecryptAnimating}
          className="mt-4 w-full flex items-center justify-center gap-2 px-6 py-3 bg-gradient-to-r from-emerald-600 to-teal-600 hover:from-emerald-700 hover:to-teal-700 disabled:from-gray-400 disabled:to-gray-500 text-white font-medium rounded-xl transition-all shadow-lg shadow-emerald-500/25">
          <Play className="w-5 h-5" />
          {isAnimating ? 'Encrypting...' : 'Start Encryption'}
        </button>
      </div>

      {/* ==================== ENCRYPTION ANIMATION ==================== */}
      {(isAnimating || animationPhase === 'encrypted') && displayMappings.length > 0 && (
        <div className="bg-white dark:bg-gray-800 rounded-2xl shadow-sm border-2 border-emerald-500 p-6">
          <div className="flex items-center gap-2 mb-4">
            <Lock className={`w-5 h-5 text-emerald-500 ${isAnimating ? 'animate-pulse' : ''}`} />
            <h3 className="font-semibold text-gray-900 dark:text-white">
              {animationPhase === 'char-to-dna' ? 'Encrypting: Character → DNA' : 'Encryption Complete!'}
            </h3>
            <ArrowDown className="w-4 h-4 text-emerald-500 ml-2" />
          </div>

          <div className="flex flex-wrap gap-3">
            {displayMappings.map((mapping, idx) => (
              <div key={idx} className={`relative flex flex-col items-center transition-all duration-300 ${currentCharIndex === idx ? 'scale-110 z-10' : ''}`}>
                {/* Character */}
                <div className={`w-14 h-14 rounded-xl flex items-center justify-center text-2xl font-bold font-mono transition-all duration-300 border-2
                  ${currentCharIndex === idx ? 'bg-emerald-500 text-white border-emerald-600 shadow-lg shadow-emerald-500/50 animate-bounce'
                    : showDnaForChar.includes(idx) ? 'bg-emerald-100 dark:bg-emerald-900/30 text-emerald-700 dark:text-emerald-400 border-emerald-300 dark:border-emerald-700'
                      : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 border-gray-200 dark:border-gray-600'}`}>
                  {mapping.char === ' ' ? '␣' : mapping.char}
                </div>
                <span className="text-[10px] text-gray-400 mt-1 font-mono">ASCII: {mapping.ascii}</span>

                {showDnaForChar.includes(idx) && (
                  <>
                    <div className="text-emerald-500 my-1 text-lg animate-fade-in">↓</div>
                    <div className="flex gap-0.5 animate-fade-in">
                      {mapping.dna.split('').map((base, baseIdx) => (
                        <span key={baseIdx} className={`w-7 h-7 rounded-lg text-sm font-bold flex items-center justify-center ${getDnaColor(base)} animate-pop-in shadow-sm`}
                          style={{ animationDelay: `${baseIdx * 80}ms` }}>{base}</span>
                      ))}
                    </div>
                  </>
                )}
              </div>
            ))}
          </div>

          {animationPhase === 'encrypted' && result && (
            <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
              <div className="flex items-center justify-between mb-2">
                <p className="text-xs text-gray-500 uppercase tracking-wide">DNA Sequence</p>
                <button onClick={() => copyToClipboard(result.dna_encoded, 'dna')} className="flex items-center gap-1 px-2 py-1 text-xs text-gray-500 hover:text-emerald-600">
                  {copied === 'dna' ? <Check className="w-3 h-3" /> : <Copy className="w-3 h-3" />} Copy
                </button>
              </div>
              <div className="p-3 bg-emerald-50 dark:bg-emerald-900/20 rounded-xl font-mono text-sm break-all">
                {result.dna_encoded.split('').map((base, i) => (
                  <span key={i} className={`font-bold ${base === 'A' ? 'text-green-600' : base === 'T' ? 'text-red-600' : base === 'G' ? 'text-amber-600' : 'text-blue-600'}`}>{base}</span>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {/* Encrypted Data */}
      {result && animationPhase === 'encrypted' && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="flex items-center justify-between mb-2">
              <label className="flex items-center gap-2 text-xs font-medium text-gray-500"><Lock className="w-3 h-3 text-purple-500" /> Encrypted (AES-256-GCM)</label>
              <button onClick={() => copyToClipboard(result.encrypted, 'enc')} className="text-xs text-gray-400 hover:text-purple-500">
                {copied === 'enc' ? <Check className="w-3 h-3" /> : <Copy className="w-3 h-3" />}
              </button>
            </div>
            <div className="p-2 bg-purple-50 dark:bg-purple-900/20 rounded-lg font-mono text-xs break-all text-purple-800 dark:text-purple-200 max-h-20 overflow-auto">{result.encrypted}</div>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="flex items-center justify-between mb-2">
              <label className="flex items-center gap-2 text-xs font-medium text-gray-500"><Lock className="w-3 h-3 text-amber-500" /> Encryption Key</label>
              <button onClick={() => copyToClipboard(result.key, 'key')} className="text-xs text-gray-400 hover:text-amber-500">
                {copied === 'key' ? <Check className="w-3 h-3" /> : <Copy className="w-3 h-3" />}
              </button>
            </div>
            <div className="p-2 bg-amber-50 dark:bg-amber-900/20 rounded-lg font-mono text-xs break-all text-amber-800 dark:text-amber-200 max-h-20 overflow-auto">{result.key}</div>
          </div>
        </div>
      )}

      {/* Decrypt Button */}
      {result && animationPhase === 'encrypted' && decryptPhase === 'idle' && (
        <button onClick={handleDecryptWithAnimation} disabled={isDecryptAnimating}
          className="w-full flex items-center justify-center gap-2 px-6 py-3 bg-gradient-to-r from-purple-600 to-indigo-600 hover:from-purple-700 hover:to-indigo-700 text-white font-medium rounded-xl transition-all shadow-lg">
          <Unlock className="w-5 h-5" /> Start Decryption Animation
        </button>
      )}

      {/* ==================== DECRYPTION ANIMATION ==================== */}
      {(isDecryptAnimating || decryptPhase === 'done') && decryptMappings.length > 0 && (
        <div className="bg-white dark:bg-gray-800 rounded-2xl shadow-sm border-2 border-purple-500 p-6">
          <div className="flex items-center gap-2 mb-4">
            <Unlock className={`w-5 h-5 text-purple-500 ${isDecryptAnimating ? 'animate-pulse' : ''}`} />
            <h3 className="font-semibold text-gray-900 dark:text-white">
              {decryptPhase === 'dna-to-char' ? 'Decrypting: DNA → Character' : 'Decryption Complete!'}
            </h3>
            <ArrowUp className="w-4 h-4 text-purple-500 ml-2" />
          </div>

          <div className="flex flex-wrap gap-3">
            {decryptMappings.map((mapping, idx) => (
              <div key={idx} className={`relative flex flex-col items-center transition-all duration-300 ${decryptCharIndex === idx ? 'scale-110 z-10' : ''}`}>
                {/* DNA Bases (shown first in decryption) */}
                <div className={`flex gap-0.5 ${decryptCharIndex === idx ? 'animate-pulse' : ''}`}>
                  {mapping.dna.split('').map((base, baseIdx) => (
                    <span key={baseIdx} className={`w-7 h-7 rounded-lg text-sm font-bold flex items-center justify-center ${getDnaColor(base)} 
                      ${decryptCharIndex === idx ? 'ring-2 ring-purple-500 ring-offset-1' : ''} shadow-sm`}>{base}</span>
                  ))}
                </div>

                {showCharForDna.includes(idx) && (
                  <>
                    <div className="text-purple-500 my-1 text-lg animate-fade-in">↓</div>
                    {/* Character (revealed after) */}
                    <div className="w-14 h-14 rounded-xl flex items-center justify-center text-2xl font-bold font-mono bg-purple-100 dark:bg-purple-900/30 text-purple-700 dark:text-purple-400 border-2 border-purple-300 dark:border-purple-700 animate-pop-in shadow-lg">
                      {mapping.char === ' ' ? '␣' : mapping.char}
                    </div>
                    <span className="text-[10px] text-gray-400 mt-1 font-mono animate-fade-in">ASCII: {mapping.ascii}</span>
                  </>
                )}
              </div>
            ))}
          </div>

          {decryptPhase === 'done' && decryptResult && (
            <div className="mt-6 pt-4 border-t border-gray-200 dark:border-gray-700">
              <div className="p-4 bg-gradient-to-r from-green-50 to-emerald-50 dark:from-green-900/20 dark:to-emerald-900/20 rounded-xl border-2 border-green-500">
                <div className="flex items-center gap-2 mb-2">
                  <Check className="w-5 h-5 text-green-500" />
                  <span className="text-sm font-medium text-green-700 dark:text-green-400">Original Text Recovered!</span>
                </div>
                <p className="text-3xl font-bold text-green-900 dark:text-green-100 font-mono">{decryptResult.decrypted}</p>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Info */}
      <div className="bg-gray-50 dark:bg-gray-800/50 rounded-xl p-4 text-sm text-gray-600 dark:text-gray-400 border border-gray-200 dark:border-gray-700">
        <p className="font-semibold text-gray-900 dark:text-white mb-1">100% Rust Backend</p>
        <p>All encryption, DNA encoding, and decryption runs in the Rust backend. Frontend only animates the results.</p>
      </div>
    </div>
  )
}
