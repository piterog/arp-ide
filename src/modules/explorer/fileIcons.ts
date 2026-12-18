// Material Icon Theme 5.41.0 (MIT): see src/assets/file-icons/LICENSE and ADR 025.
const urls = import.meta.glob<string>('../../assets/file-icons/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
})

// Associations taken from the theme's own manifest, limited to the copied icons.
const byName: Record<string, string> = {
  '.editorconfig': 'editorconfig',
  '.env': 'tune',
  '.gitattributes': 'git',
  '.gitignore': 'git',
  '.gitkeep': 'git',
  '.gitmodules': 'git',
  '.npmrc': 'npm',
  artisan: 'laravel',
  'changelog.md': 'changelog',
  'compose.yaml': 'docker',
  'compose.yml': 'docker',
  'composer.lock': 'json',
  'docker-compose.yaml': 'docker',
  'docker-compose.yml': 'docker',
  dockerfile: 'docker',
  license: 'license',
  'license.md': 'license',
  'package-lock.json': 'nodejs',
  'package.json': 'nodejs',
  'phpunit.xml': 'phpunit',
  'phpunit.xml.dist': 'phpunit',
  'readme.md': 'readme',
  'tsconfig.json': 'tsconfig',
  'vite.config.js': 'vite',
  'vite.config.ts': 'vite',
}
const byExtension: Record<string, string> = {
  bash: 'console',
  'blade.php': 'laravel',
  cjs: 'javascript',
  css: 'css',
  env: 'tune',
  fish: 'console',
  gif: 'image',
  html: 'html',
  ico: 'image',
  ini: 'settings',
  jpeg: 'image',
  jpg: 'image',
  js: 'javascript',
  json: 'json',
  lock: 'lock',
  log: 'log',
  md: 'markdown',
  mjs: 'javascript',
  php: 'php',
  png: 'image',
  sass: 'sass',
  scss: 'sass',
  sh: 'console',
  sql: 'database',
  svg: 'svg',
  toml: 'toml',
  ts: 'typescript',
  txt: 'document',
  vue: 'vue',
  webp: 'image',
  xml: 'xml',
  yaml: 'yaml',
  yml: 'yaml',
  zsh: 'console',
}

export const iconNames = [
  ...new Set([...Object.values(byName), ...Object.values(byExtension)]),
]

export function iconUrl(icon: string): string | undefined {
  return urls[`../../assets/file-icons/${icon}.svg`]
}

export function fileIcon(
  path: string,
  kind: 'file' | 'directory',
  open = false,
): string | undefined {
  if (kind === 'directory') return iconUrl(open ? 'folder-open' : 'folder')
  const name = path.slice(path.lastIndexOf('/') + 1).toLowerCase()
  const named = byName[name] ?? (name.startsWith('.env.') ? 'tune' : undefined)
  if (named) return iconUrl(named)
  // Longest extension first, so `view.blade.php` is Blade before PHP.
  for (
    let dot = name.indexOf('.', 1);
    dot !== -1;
    dot = name.indexOf('.', dot + 1)
  ) {
    const icon = byExtension[name.slice(dot + 1)]
    if (icon) return iconUrl(icon)
  }
  return iconUrl('file')
}
