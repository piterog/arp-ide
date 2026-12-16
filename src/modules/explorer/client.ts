import { invoke } from '@tauri-apps/api/core'
import type { WorkspaceId } from '../../shared/contracts/poc'
import type { Entry, EntryList } from '../../shared/contracts/workbench'

export function listChildren(workspaceId: WorkspaceId, path?: string) {
  return invoke<EntryList>('workspace_list_children', { workspaceId, path })
}

export function createEntry(
  workspaceId: WorkspaceId,
  parent: string | undefined,
  name: string,
  kind: Entry['kind'],
) {
  return invoke<Entry>('workspace_create_entry', {
    workspaceId,
    parent,
    name,
    kind,
  })
}
