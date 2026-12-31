export type WorkspaceId = string
export type WorkspaceTrust = 'untrusted' | 'trusted'
export type PhpTarget = `${number}.${number}`

export interface WorkspaceTarget {
  readonly phpTarget: PhpTarget
  readonly laravelMajor: number | null
}

export type Analysis =
  | {
      readonly state: 'pending'
      readonly reason:
        | 'missing'
        | 'invalid'
        | 'ambiguous'
        | 'incompatible'
        | 'unavailable'
        | 'limit'
      readonly suggestion?: PhpTarget | null
      readonly generation: number
    }
  | {
      readonly state: 'defined'
      readonly target: WorkspaceTarget
      readonly source: 'platform' | 'exact' | 'minimum' | 'manual'
      readonly generation: number
    }

export function isAnalysis(
  value: unknown,
  supported: readonly WorkspaceTarget[],
): value is Analysis {
  if (!value || typeof value !== 'object') return false
  const candidate = value as Record<string, unknown>
  if (
    typeof candidate.generation !== 'number' ||
    !Number.isSafeInteger(candidate.generation) ||
    candidate.generation < 0
  )
    return false
  if (candidate.state === 'defined')
    return (
      typeof candidate.source === 'string' &&
      ['platform', 'exact', 'minimum', 'manual'].includes(candidate.source) &&
      isWorkspaceTarget(candidate.target, supported)
    )
  return (
    candidate.state === 'pending' &&
    !('target' in candidate) &&
    typeof candidate.reason === 'string' &&
    [
      'missing',
      'invalid',
      'ambiguous',
      'incompatible',
      'unavailable',
      'limit',
    ].includes(candidate.reason) &&
    (candidate.suggestion == null ||
      supported.some((t) => t.phpTarget === candidate.suggestion))
  )
}

export interface Workspace {
  readonly id: WorkspaceId
  readonly label: string
  readonly analysis: Analysis
  readonly trust: WorkspaceTrust
}

export type CredentialStatus = 'available'

export interface CredentialProbe {
  readonly status: CredentialStatus
}

export type OperationId = string
export type FileEncoding = 'utf8' | 'utf8Bom'
export type LineEnding = 'lf' | 'crLf' | 'cr' | 'mixed'

export interface FileRevision {
  readonly path: string
  readonly digest: string
  readonly encoding: FileEncoding
}

export interface FileReadResult {
  readonly revision: FileRevision
  readonly text: string
  readonly eol: LineEnding
  readonly readOnly: boolean
  readonly readOnlyReason?: string
}

export interface RecoverySnapshot {
  readonly path: string
  readonly baseDigest: string
  readonly textDigest: string
  readonly encoding: FileEncoding
  readonly eol: LineEnding
  readonly text: string
  readonly savedAt: number
  readonly conflict: boolean
}

export type OperationState =
  'running' | 'cancelling' | 'succeeded' | 'failed' | 'cancelled'

export interface OperationBudget {
  readonly controlMessageBytes: number
  readonly fileBytes: number
  readonly streamChunkBytes: number
  readonly queuedBytes: number
  readonly searchResults: number
  readonly timeoutMs: number | null
  readonly gracefulShutdownMs: number
  readonly forcedShutdownMs: number
}

export interface Operation {
  readonly id: OperationId
  readonly workspaceId: WorkspaceId
  readonly state: OperationState
  readonly budget: OperationBudget
}

export type ErrorCode =
  | 'INVALID_INPUT'
  | 'UNAUTHORIZED'
  | 'UNTRUSTED'
  | 'NOT_FOUND'
  | 'CONFLICT'
  | 'UNSUPPORTED_ENCODING'
  | 'TOOL_MISSING'
  | 'TOOL_FAILED'
  | 'LIMIT_EXCEEDED'
  | 'CANCELLED'
  | 'CREDENTIALS_UNAVAILABLE'
  | 'CLEANUP_FAILED'
  | 'INTERNAL'

export interface AppError {
  readonly code: ErrorCode
  readonly message: string
  readonly retryable: boolean
  readonly operationId?: OperationId
}

const errorCodes: readonly ErrorCode[] = [
  'INVALID_INPUT',
  'UNAUTHORIZED',
  'UNTRUSTED',
  'NOT_FOUND',
  'CONFLICT',
  'UNSUPPORTED_ENCODING',
  'TOOL_MISSING',
  'TOOL_FAILED',
  'LIMIT_EXCEEDED',
  'CANCELLED',
  'CREDENTIALS_UNAVAILABLE',
  'CLEANUP_FAILED',
  'INTERNAL',
]

export function isWorkspaceTarget(
  value: unknown,
  supported: readonly WorkspaceTarget[],
): value is WorkspaceTarget {
  if (!value || typeof value !== 'object') return false
  const candidate = value as Record<string, unknown>
  return (
    typeof candidate.phpTarget === 'string' &&
    (candidate.laravelMajor === null ||
      (typeof candidate.laravelMajor === 'number' &&
        Number.isInteger(candidate.laravelMajor))) &&
    supported.some(
      (target) =>
        target.phpTarget === candidate.phpTarget &&
        target.laravelMajor === candidate.laravelMajor,
    )
  )
}

export function isOperationId(value: unknown): value is OperationId {
  return (
    typeof value === 'string' &&
    /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(
      value,
    )
  )
}

export function isAppError(value: unknown): value is AppError {
  if (!value || typeof value !== 'object') return false
  const candidate = value as Record<string, unknown>
  return (
    typeof candidate.code === 'string' &&
    errorCodes.includes(candidate.code as ErrorCode) &&
    typeof candidate.message === 'string' &&
    typeof candidate.retryable === 'boolean' &&
    (candidate.operationId === undefined ||
      isOperationId(candidate.operationId))
  )
}

export interface TerminalInfo {
  readonly shell: {
    readonly name: string
    readonly origin: 'account' | 'environment' | 'fallback'
  }
  readonly folder: string
  readonly id: string
  readonly rows: number
  readonly columns: number
}
export type TerminalOutput =
  | { type: 'data'; data: number[] }
  | { type: 'exited'; data: { code: number | null } }
  | { type: 'closed' | 'failed' | 'folder' }
export interface TerminalFrame {
  readonly folder?: string | null
  readonly id: string
  readonly sequence: number
  readonly event: TerminalOutput
}

export interface GitFailure {
  readonly retryable?: boolean
  readonly code: string
  readonly message: string
  readonly exitCode: number | null
  readonly mayHaveChanged: boolean
}
export interface GitStatusEntry {
  readonly index: string
  readonly worktree: string
  readonly path: string
  readonly originalPath: string | null
}
export type GitRequest =
  | {
      type:
        | 'status'
        | 'pull'
        | 'push'
        | 'head'
        | 'fetchUpstream'
        | 'pullUpstream'
        | 'pushUpstream'
    }
  | { type: 'diff'; staged: boolean }
  | { type: 'fileComparison'; path: string; scope: 'staged' | 'unstaged' }
  | { type: 'history'; cursor?: string }
  | { type: 'historyDismiss'; cursor: string }
  | { type: 'localBranches' }
  | {
      type: 'compareBranches'
      session: string
      leftBranchId: string
      rightBranchId: string
    }
  | {
      type: 'compareBranchesNext'
      session: string
      comparisonId: string
      cursor: string
    }
  | {
      type: 'compareBranchFile'
      session: string
      comparisonId: string
      fileId: string
    }
  | {
      type: 'previewBranchCreate'
      session: string
      name: string
      baseBranchId: string
    }
  | {
      type: 'previewBranchSwitch'
      session: string
      targetBranchId: string
    }
  | {
      type: 'confirmBranchMutation'
      session: string
      confirmationId: string
    }
  | { type: 'localConflicts'; session: string }
  | {
      type: 'readConflictSide'
      session: string
      conflictId: string
      side: GitConflictSideName
    }
  | {
      type: 'previewConflictResolution'
      session: string
      conflictId: string
      resolvedText: string
    }
  | {
      type: 'confirmConflictResolution'
      session: string
      confirmationId: string
    }
  | { type: 'listConflictRecoveries' }
  | { type: 'recoverConflict'; recoveryId: string }
  | { type: 'stage' | 'unstage'; paths: string[] }
  | {
      type: 'stageObserved' | 'unstageObserved'
      paths: string[]
      revision: string
    }
  | { type: 'commit'; message: string; push: boolean }
export type GitComparisonSide =
  | { state: 'present'; text: string; revision: string }
  | { state: 'absent'; text: null; revision: null }
export interface GitHistoryCommit {
  readonly oid: string
  readonly parents: readonly string[]
  readonly author: string
  readonly authoredAt: number
  readonly subject: string
  readonly shallowBoundary: boolean
}
export interface GitHistoryPage {
  readonly type: 'history'
  readonly headOid: string | null
  readonly commits: readonly GitHistoryCommit[]
  readonly nextCursor: string | null
  readonly limitReached: boolean
}
export interface GitBranch {
  readonly id: string
  readonly name: string
  readonly isHead: boolean
}
export type GitBranchMutationKind = 'create' | 'switch'
export interface GitBranchMutationPreview {
  readonly type: 'branchMutationPreview'
  readonly session: string
  readonly confirmationId: string
  readonly kind: GitBranchMutationKind
  readonly branchName: string
  readonly baseBranch: string | null
  readonly currentBranch: string | null
  readonly worktreeChangeCount: number
}
export interface GitBranchMutationResult {
  readonly type: 'branchMutationResult'
  readonly kind: GitBranchMutationKind
  readonly branchName: string
  readonly headChanged: boolean
}
export type GitConflictSideName = 'base' | 'ours' | 'theirs'
export interface GitConflict {
  readonly id: string
  readonly path: string
  readonly byteCount: number
  readonly supported: boolean
  readonly reason: string | null
}
export interface GitConflictsPage {
  readonly type: 'localConflicts'
  readonly session: string
  readonly conflicts: readonly GitConflict[]
}
export interface GitConflictSide {
  readonly type: 'conflictSide'
  readonly conflictId: string
  readonly side: GitConflictSideName
  readonly text: string
}
export interface GitConflictResolutionPreview {
  readonly type: 'conflictResolutionPreview'
  readonly session: string
  readonly confirmationId: string
  readonly path: string
  readonly byteCount: number
}
export interface GitConflictRecovery {
  readonly id: string
  readonly path: string
  readonly committed: boolean
}
export interface GitConflictRecoveries {
  readonly type: 'conflictRecoveries'
  readonly recoveries: readonly GitConflictRecovery[]
}
export interface GitBranchesPage {
  readonly type: 'localBranches'
  readonly session: string
  readonly branches: readonly GitBranch[]
}
export interface GitCommitFile {
  readonly id: string
  readonly status: string
  readonly path: string
  readonly originalPath: string | null
}
export interface GitBranchComparisonPage {
  readonly type: 'branchComparison'
  readonly session: string
  readonly comparisonId: string
  readonly leftBranch: string
  readonly rightBranch: string
  readonly files: readonly GitCommitFile[]
  readonly nextCursor: string | null
}
export interface GitCommitFileComparison {
  readonly type: 'commitFileComparison'
  readonly path: string
  readonly originalPath: string | null
  readonly left: GitComparisonSide
  readonly right: GitComparisonSide
}
export type GitResponse =
  | { type: 'fetchCompleted'; forced: boolean }
  | GitHistoryPage
  | GitBranchesPage
  | GitBranchComparisonPage
  | GitCommitFileComparison
  | GitBranchMutationPreview
  | GitBranchMutationResult
  | GitConflictsPage
  | GitConflictSide
  | GitConflictResolutionPreview
  | GitConflictRecoveries
  | { type: 'conflictResolutionResult'; path: string }
  | {
      type: 'status'
      entries: GitStatusEntry[]
      revision?: string | null
      revisionError?: string | null
    }
  | { type: 'diff'; text: string }
  | {
      type: 'fileComparison'
      path: string
      scope: 'staged' | 'unstaged'
      left: GitComparisonSide
      right: GitComparisonSide
    }
  | { type: 'completed' }
  | { type: 'commit'; oid: string; pushError: GitFailure | null }
  | { type: 'head'; branch: string | null; upstream: string | null }
export interface GitEvent {
  readonly operationId: string
  readonly reply:
    | { type: 'response'; data: GitResponse }
    | { type: 'error'; data: GitFailure }
}

export interface SearchQuery {
  pattern: string
  regex: boolean
  extensions: string[]
  excludes: string[]
}
export interface SearchMatch {
  readonly path: string
  readonly line: number
  readonly text: string
  readonly ranges: readonly { start: number; end: number }[]
}
export type SearchPayload =
  | { type: 'fileNames'; paths: string[]; truncated: boolean }
  | { type: 'match'; result: SearchMatch }
  | { type: 'externalChange'; path: string }
  | {
      type: 'finished'
      status: 'succeeded' | 'cancelled' | 'failed'
      count: number
      error: string | null
      diagnostic: string | null
    }
export interface SearchEvent {
  readonly id: string
  readonly sequence: number
  readonly payload: SearchPayload
}

export type ToolBlockedReason =
  | 'missing'
  | 'notValidated'
  | 'notPrepared'
  | 'unsupported'
  | 'resourceLimit'
  | 'busy'
  | 'preparationFailed'
export interface GenerationReview {
  readonly permitId: string
  readonly provider: Exclude<AiProvider, 'none'>
  readonly model: string
  readonly destination: 'Anthropic' | 'OpenAI'
  readonly version: string
  readonly policyRevision: string
  readonly expiresInMs: number
}
export type AiRequest =
  | { type: 'preview' }
  | {
      type: 'generate'
      contextId: string
      permitId: string
      provider: Exclude<AiProvider, 'none'>
      model: string
    }
export interface ContextPreview {
  readonly id: string
  readonly diffDigest: string
  readonly files: readonly string[]
  readonly text: string
  readonly prompt: string
  readonly promptTrusted: boolean
  readonly generation: GenerationReview | null
  readonly blockedReason: ToolBlockedReason | null
  readonly state:
    'preview' | 'generating' | 'ready' | 'stale' | 'cancelled' | 'failed'
}
export interface Suggestion {
  readonly contextId: string
  readonly diffDigest: string
  readonly title: string
  readonly body: string
  readonly summary: string
  readonly usage: string | null
}
export type AiReply =
  | { type: 'preview'; data: ContextPreview }
  | { type: 'suggestion'; data: Suggestion }
  | { type: 'error'; data: AppError }
export type AiProvider = 'none' | 'claude' | 'codex'
export interface AiSettings {
  readonly provider: AiProvider
  readonly model: string
}
export interface AiToolsStatus {
  readonly settings: AiSettings
  readonly tools: readonly {
    readonly provider: Exclude<AiProvider, 'none'>
    readonly available: boolean
    readonly version: string | null
    readonly validated: boolean
    readonly blockedReason: ToolBlockedReason | null
  }[]
}
export const aiProviders: Record<
  Exclude<AiProvider, 'none'>,
  { readonly label: string; readonly destination: string }
> = {
  claude: { label: 'Claude Code', destination: 'Anthropic' },
  codex: { label: 'Codex', destination: 'OpenAI' },
}
export interface AiEvent {
  readonly operationId: string
  readonly reply: AiReply
}
