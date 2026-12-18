import type { WorkspaceId } from './poc'

export type ToolPanel = 'search' | 'terminal' | 'git' | 'ai'
export interface OpenTarget {
  workspaceId: WorkspaceId
  path: string
  origin: 'manual' | 'explorer' | 'search' | 'git' | 'php' | 'quick' | 'session'
  line?: number
  column?: number
  focus?: boolean
}

export interface Entry {
  path: string
  kind: 'file' | 'directory'
  /** Matched by the project's ignore files (ADR 024); shown dimmed. */
  ignored?: boolean
}

export interface EntryList {
  entries: Entry[]
  truncated: boolean
}

export interface TabState {
  path: string
  dirty: boolean
}

export interface RecentFile {
  path: string
  line?: number
  column?: number
}

export interface SessionLayout {
  version: 1
  tabs: Required<RecentFile>[]
  active: string | null
  dimensions: { project: number; bottom: number; right: number }
}

export interface RestoredSession {
  layout: SessionLayout
  skipped: number
}
