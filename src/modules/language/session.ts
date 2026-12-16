import type { WorkspaceId } from '../../shared/contracts/poc'

export interface LanguageSession {
  startup: Promise<void>
  subscribers: Map<string, (payload: unknown) => void>
  version: number
}

export const languageSessions = new Map<WorkspaceId, LanguageSession>()

export function resetLanguageSession(workspaceId: WorkspaceId): void {
  languageSessions.get(workspaceId)?.subscribers.clear()
  languageSessions.delete(workspaceId)
}
