export const fontFamilies = [
  'monospace',
  'Adwaita Mono',
  'Source Code Pro',
  'Liberation Mono',
]
export const fontSizes = [11, 12, 13, 14, 15, 16, 18, 20, 22, 24]
export const tabSizes = [2, 4, 8]

export interface EditorSettings {
  fontFamily: string
  fontSize: number
  tabSize: number
  insertSpaces: boolean
}

export const defaultEditorSettings: EditorSettings = {
  fontFamily: 'monospace',
  fontSize: 14,
  tabSize: 4,
  insertSpaces: true,
}

export function validatedSettings(
  value?: Partial<EditorSettings>,
): EditorSettings {
  const candidate = { ...defaultEditorSettings, ...value }
  return {
    fontFamily: fontFamilies.includes(candidate.fontFamily)
      ? candidate.fontFamily
      : defaultEditorSettings.fontFamily,
    fontSize: fontSizes.includes(candidate.fontSize)
      ? candidate.fontSize
      : defaultEditorSettings.fontSize,
    tabSize: tabSizes.includes(candidate.tabSize)
      ? candidate.tabSize
      : defaultEditorSettings.tabSize,
    insertSpaces:
      typeof candidate.insertSpaces === 'boolean'
        ? candidate.insertSpaces
        : defaultEditorSettings.insertSpaces,
  }
}
