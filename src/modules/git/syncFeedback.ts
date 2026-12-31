export type GitSyncKind = 'fetch' | 'pull' | 'push'
export type GitSyncFeedback = {
  kind: GitSyncKind
  state: 'loading' | 'success' | 'leaving'
}
