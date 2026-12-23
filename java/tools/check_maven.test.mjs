import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const pom = readFileSync('java/pom.xml', 'utf8');

function check(pomText = pom, workflowText = workflow) {
  const root = mkdtempSync(join(tmpdir(), 'sequences-maven-'));
  try {
    writeFileSync(join(root, 'pom.xml'), pomText);
    writeFileSync(join(root, 'maven.yml'), workflowText);
    const result = spawnSync('python3', ['-I', 'java/tools/check_maven.py',
      join(root, 'pom.xml'), 'Cargo.toml', join(root, 'maven.yml')],
    { encoding: 'utf8', timeout: 5_000 });
    assert.ifError(result.error);
    return result;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given the Maven files, when checked, then the package metadata and tag-only publication pass', () => {
  const result = check();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given manual dispatch on a version tag, when checked, then publication is rejected', () => {
  const unsafe = workflow.replace("github.event_name == 'push' && ", '');
  const result = check(pom, unsafe);
  assert.notEqual(result.status, 0, 'manual dispatch must not publish');
  assert.match(result.stderr, /publish needs a push event/);
});

test('Given a mismatched Maven version, when checked, then validation fails', () => {
  const result = check(pom.replace(/<version>[^<]+<\/version>/, '<version>0.0.0</version>'));
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /pom version differs/);
});

test('Given an unpinned action, when checked, then validation fails', () => {
  const result = check(pom, workflow.replace(/actions\/checkout@[0-9a-f]{40}/g, 'actions/checkout@main'));
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /not pinned/);
});
