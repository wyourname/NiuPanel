import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const numericVersionPattern = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/
const bumpableFiles = [
  'niupanel/Cargo.toml',
  'Cargo.lock',
  'niupanelweb/package.json',
]

export function validateReleaseVersions(coreVersion, webVersion) {
  if (!numericVersionPattern.test(coreVersion || '')) {
    throw new Error(`Core version must be numeric semver X.Y.Z, got ${coreVersion}`)
  }
  if (!numericVersionPattern.test(webVersion || '')) {
    throw new Error(`Web version must be numeric semver X.Y.Z, got ${webVersion}`)
  }
}

export function updateCoreCargoToml(source, coreVersion) {
  const packageSectionMatch = source.match(/^\[package\]\r?\n[\s\S]*?(?=^\[|\Z)/m)
  // Fallback scan line-by-line so CRLF/LF and EOF without trailing newline are handled cleanly.
  const lines = source.split(/\r?\n/)
  const newline = source.includes('\r\n') ? '\r\n' : '\n'
  let inPackage = false
  let updated = false

  for (let i = 0; i < lines.length; i += 1) {
    const trimmed = lines[i].trim()
    if (trimmed.startsWith('[') && trimmed.endsWith(']')) {
      inPackage = trimmed === '[package]'
      continue
    }
    if (inPackage && /^version\s*=\s*"[^"]+"/.test(trimmed)) {
      lines[i] = lines[i].replace(/^(version\s*=\s*")[^"]+(")/, `$1${coreVersion}$2`)
      updated = true
      break
    }
  }

  if (!updated && !packageSectionMatch) {
    throw new Error('Could not find [package] version field in niupanel/Cargo.toml')
  }
  if (!updated) {
    throw new Error('Could not find version field under [package] in niupanel/Cargo.toml')
  }
  return lines.join(newline)
}

export function updateCargoLock(source, coreVersion) {
  const newline = source.includes('\r\n') ? '\r\n' : '\n'
  const lines = source.split(/\r?\n/)
  let inTargetPackage = false
  let foundPackage = false
  let updated = false

  for (let i = 0; i < lines.length; i += 1) {
    const trimmed = lines[i].trim()
    if (trimmed === '[[package]]') {
      inTargetPackage = false
      continue
    }
    if (trimmed === 'name = "niupanel"') {
      inTargetPackage = true
      foundPackage = true
      continue
    }
    if (inTargetPackage && /^version\s*=\s*"[^"]+"/.test(trimmed)) {
      lines[i] = lines[i].replace(/^(\s*version\s*=\s*")[^"]+(")/, `$1${coreVersion}$2`)
      updated = true
      break
    }
  }

  if (!foundPackage || !updated) {
    throw new Error('Could not find [[package]] entry for "niupanel" in Cargo.lock')
  }
  return lines.join(newline)
}

export function updateWebPackageJson(source, webVersion) {
  const parsed = JSON.parse(source)
  if (typeof parsed.version !== 'string') {
    throw new Error('Missing top-level version field in niupanelweb/package.json')
  }
  const newline = source.includes('\r\n') ? '\r\n' : '\n'
  const updated = source.replace(
    /^(\s*"version"\s*:\s*")[^"]+(")/m,
    `$1${webVersion}$2`,
  )
  if (updated === source && parsed.version !== webVersion) {
    throw new Error('Could not update top-level version field in niupanelweb/package.json')
  }
  const verify = JSON.parse(updated)
  if (verify.version !== webVersion) {
    throw new Error(`Expected updated Web version ${webVersion}, got ${verify.version}`)
  }
  return updated.endsWith('\n') ? updated : `${updated}${newline}`
}

function parseArgs(argv) {
  const positional = []
  let dryRun = false
  let commit = false
  for (const arg of argv) {
    if (arg === '--dry-run') dryRun = true
    else if (arg === '--commit') commit = true
    else if (arg.startsWith('--')) throw new Error(`Unknown option: ${arg}`)
    else positional.push(arg)
  }
  if (positional.length !== 2) {
    throw new Error('Usage: node scripts/bump-release.mjs <core-version> <web-version> [--dry-run] [--commit]')
  }
  return { coreVersion: positional[0], webVersion: positional[1], dryRun, commit }
}

function ensureCleanForCommit() {
  const status = execFileSync('git', ['status', '--porcelain'], { encoding: 'utf8' })
    .split('\n')
    .filter(Boolean)
  const unexpected = status.filter((line) => {
    const file = line.slice(3).trim()
    return !bumpableFiles.includes(file)
  })
  if (unexpected.length > 0) {
    throw new Error(
      `Refusing --commit with unrelated working tree changes:\n${unexpected.join('\n')}`,
    )
  }
}

function main() {
  const { coreVersion, webVersion, dryRun, commit } = parseArgs(process.argv.slice(2))
  validateReleaseVersions(coreVersion, webVersion)

  const coreCargo = readFileSync('niupanel/Cargo.toml', 'utf8')
  const cargoLock = readFileSync('Cargo.lock', 'utf8')
  const webPackage = readFileSync('niupanelweb/package.json', 'utf8')

  const nextCoreCargo = updateCoreCargoToml(coreCargo, coreVersion)
  const nextCargoLock = updateCargoLock(cargoLock, coreVersion)
  const nextWebPackage = updateWebPackageJson(webPackage, webVersion)

  if (dryRun) {
    console.log(JSON.stringify({ core: coreVersion, web: webVersion, files: bumpableFiles }, null, 2))
    return
  }

  if (commit) ensureCleanForCommit()

  writeFileSync('niupanel/Cargo.toml', nextCoreCargo)
  writeFileSync('Cargo.lock', nextCargoLock)
  writeFileSync('niupanelweb/package.json', nextWebPackage)

  execFileSync('node', ['scripts/verify-version-contract.mjs'], { stdio: 'inherit' })
  execFileSync('node', ['scripts/verify-version-contract.mjs', `Core-v${coreVersion}`], { stdio: 'inherit' })
  execFileSync('node', ['scripts/verify-version-contract.mjs', `web-v${webVersion}`], { stdio: 'inherit' })
  execFileSync('node', ['scripts/prepare-panel-release.mjs', '--dry-run'], {
    stdio: 'inherit',
    env: {
      ...process.env,
      PANEL_VERSION: coreVersion,
      UPDATE_CHANNEL: 'preview',
    },
  })

  if (commit) {
    execFileSync('git', ['add', ...bumpableFiles], { stdio: 'inherit' })
    execFileSync('git', ['commit', '-m', `release: bump Core ${coreVersion} and Web ${webVersion}`], {
      stdio: 'inherit',
    })
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) main()
