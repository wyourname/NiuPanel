import assert from 'node:assert/strict'
import test from 'node:test'
import {
  updateCargoLock,
  updateCoreCargoToml,
  updateWebPackageJson,
  validateReleaseVersions,
} from './bump-release.mjs'

test('validateReleaseVersions accepts plain numeric semver and rejects prereleases', () => {
  assert.doesNotThrow(() => validateReleaseVersions('0.8.8', '2.0.8'))
  assert.throws(() => validateReleaseVersions('0.8.8-beta.1', '2.0.8'))
  assert.throws(() => validateReleaseVersions('0.8.8', 'v2.0.8'))
  assert.throws(() => validateReleaseVersions('0.08.8', '2.0.8'))
})

test('updateCoreCargoToml updates only [package] version', () => {
  const input = `[package]
name = "niupanel"
version = "0.8.7"
edition.workspace = true

[dependencies]
version = "1.2.3"
serde = { version = "1.0.230" }
`
  const output = updateCoreCargoToml(input, '0.8.8')
  assert.match(output, /\[package\]\nname = "niupanel"\nversion = "0\.8\.8"/)
  assert.match(output, /\[dependencies\]\nversion = "1\.2\.3"/)
  assert.match(output, /serde = \{ version = "1\.0\.230" \}/)
})

test('updateCargoLock updates only the niupanel package entry', () => {
  const input = `[[package]]
name = "niupanel-common"
version = "0.1.3"

[[package]]
name = "niupanel"
version = "0.8.7"
dependencies = [
 "anyhow",
]

[[package]]
name = "niupanel-core"
version = "0.2.2"
`
  const output = updateCargoLock(input, '0.8.8')
  assert.match(output, /name = "niupanel-common"\nversion = "0\.1\.3"/)
  assert.match(output, /name = "niupanel"\nversion = "0\.8\.8"/)
  assert.match(output, /name = "niupanel-core"\nversion = "0\.2\.2"/)
})

test('updateWebPackageJson updates top-level version and preserves formatting', () => {
  const input = `{
  "name": "niupanelweb",
  "version": "2.0.7",
  "dependencies": {
    "vue": "^3.5.48"
  }
}
`
  const output = updateWebPackageJson(input, '2.0.8')
  assert.match(output, /"version": "2\.0\.8"/)
  assert.match(output, /"vue": "\^3\.5\.48"/)
  assert.equal(output.endsWith('\n'), true)
})
