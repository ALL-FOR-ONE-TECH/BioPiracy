import { invoke } from '@tauri-apps/api/tauri'
import { open, save } from '@tauri-apps/api/dialog'
import { readTextFile } from '@tauri-apps/api/fs'

// Types
export interface EncryptOptions {
  inputPath: string
  outputPath: string
  recipientPub?: string
  compress: boolean
  dna2bit: boolean
  fileId?: string
  notes?: string
}

export interface DecryptOptions {
  inputPath: string
  outputPath: string
  secretKey?: string
  unwrapUrl?: string
}

export interface FileInfo {
  id: number
  fileId: string
  filePath: string
  createdAt: string
  size: number
  fingerprint: string
  notes?: string
}

export interface KeyPair {
  publicKey: string
  secretKey: string
  fingerprint: string
}

export interface WorkspaceInfo {
  name: string
  owner: string
  createdAt: string
  sequenceCount: number
  attachmentCount: number
}

export interface SequenceInfo {
  id: string
  label: string
  length: number
  gcContent: number
  addedAt: string
}

export interface EncryptResult {
  outputPath: string
  fingerprint: string
  secretKey?: string
  size: number
}

export interface DatabankStats {
  totalFiles: number
  totalSize: number
  compressionRatio: number
  recentFiles: FileInfo[]
}

// File dialogs
export async function selectInputFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{
      name: 'DNA Files',
      extensions: ['fasta', 'fa', 'fastq', 'fq', 'gb', 'gbk', 'txt', 'dnassf']
    }]
  })
  return selected as string | null
}

export async function selectOutputFile(defaultName: string): Promise<string | null> {
  const selected = await save({
    defaultPath: defaultName,
    filters: [{
      name: 'DNASSF Files',
      extensions: ['dnassf']
    }]
  })
  return selected
}

export async function selectDecryptOutputFile(defaultName: string): Promise<string | null> {
  const selected = await save({
    defaultPath: defaultName,
    filters: [{
      name: 'DNA Files',
      extensions: ['fasta', 'fastq', 'txt']
    }]
  })
  return selected
}

// Tauri commands - these call the Rust backend
export async function encryptFile(options: EncryptOptions): Promise<EncryptResult> {
  return await invoke('encrypt_file', { options })
}

export async function decryptFile(options: DecryptOptions): Promise<string> {
  return await invoke('decrypt_file', { options })
}

export async function inspectFile(path: string): Promise<Record<string, unknown>> {
  return await invoke('inspect_file', { path })
}

export async function generateKeyPair(): Promise<KeyPair> {
  return await invoke('generate_keypair')
}

export async function listDatabank(filter?: string): Promise<FileInfo[]> {
  return await invoke('list_databank', { filter })
}

export async function getDatabankStats(): Promise<DatabankStats> {
  return await invoke('get_databank_stats')
}

export async function deleteFromDatabank(id: number): Promise<void> {
  return await invoke('delete_from_databank', { id })
}

// Workspace commands
export async function createWorkspace(
  path: string,
  name: string,
  owner: string,
  recipientPub?: string
): Promise<void> {
  return await invoke('create_workspace', { path, name, owner, recipientPub })
}

export async function openWorkspace(path: string, secretKey: string): Promise<WorkspaceInfo> {
  return await invoke('open_workspace', { path, secretKey })
}

export async function listWorkspaceSequences(path: string, secretKey: string): Promise<SequenceInfo[]> {
  return await invoke('list_workspace_sequences', { path, secretKey })
}

export async function addSequenceToWorkspace(
  workspacePath: string,
  sequencePath: string,
  label: string,
  secretKey: string
): Promise<void> {
  return await invoke('add_sequence_to_workspace', { 
    workspacePath, sequencePath, label, secretKey 
  })
}

// Utility to read file content for preview
export async function readFileContent(path: string): Promise<string> {
  try {
    return await readTextFile(path)
  } catch {
    // Binary file, return placeholder
    return '[Binary content]'
  }
}

// Check if running in Tauri
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI__' in window
}
