import js from '@eslint/js'
import vue from 'eslint-plugin-vue'
import tseslint from 'typescript-eslint'

export default [
  {
    ignores: [
      'dist/**',
      'build/**',
      '**/*.min.js',
      'src-tauri/target/**',
      'src-tauri/gen/**',
      'coverage/**',
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  ...vue.configs['flat/essential'],
  {
    files: ['**/*.vue'],
    languageOptions: {
      parserOptions: { parser: tseslint.parser },
      globals: {
        Element: 'readonly',
        EventTarget: 'readonly',
        FocusEvent: 'readonly',
        HTMLElement: 'readonly',
        KeyboardEvent: 'readonly',
        PointerEvent: 'readonly',
        ResizeObserver: 'readonly',
        TextEncoder: 'readonly',
      },
    },
  },
]
