import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '../..');
const lockScript = path.join(repoRoot, 'native/scripts/with-native-lock.sh');
const projectYmlPath = path.join(repoRoot, 'native/iosApp/project.yml');
const pbxprojPath = path.join(repoRoot, 'native/iosApp/iosApp.xcodeproj/project.pbxproj');
const lockServicePath = path.join(
  repoRoot,
  'native/build-logic/convention/src/main/kotlin/SdkInteropLockService.kt',
);
const sdkGradlePath = path.join(repoRoot, 'native/shared/sdk/build.gradle.kts');

function spawnLocked(args, env) {
  return new Promise((resolve, reject) => {
    const child = spawn(lockScript, args, { env: { ...process.env, ...env } });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (chunk) => {
      stdout += chunk;
    });
    child.stderr.on('data', (chunk) => {
      stderr += chunk;
    });
    child.on('error', reject);
    child.on('close', (code, signal) => resolve({ code, signal, stdout, stderr }));
  });
}

function unescapePbxString(raw) {
  let out = '';
  for (let i = 0; i < raw.length; i += 1) {
    if (raw[i] === '\\' && i + 1 < raw.length) {
      const next = raw[i + 1];
      if (next === 'n') {
        out += '\n';
      } else if (next === '"') {
        out += '"';
      } else if (next === '\\') {
        out += '\\';
      } else {
        out += next;
      }
      i += 1;
    } else {
      out += raw[i];
    }
  }
  return out;
}

function extractPbxShellScript(pbxproj, phaseName) {
  const escaped = phaseName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const pattern = new RegExp(
    `name = "${escaped}";[\\s\\S]*?shellScript = "((?:\\\\.|[^"\\\\])*)";`,
  );
  const match = pbxproj.match(pattern);
  assert.ok(match, `missing shellScript for phase "${phaseName}" in project.pbxproj`);
  return unescapePbxString(match[1]);
}

function extractYmlPhaseScript(yml, phaseName) {
  const escaped = phaseName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const pattern = new RegExp(
    `- name: ${escaped}\\n[\\s\\S]*?script: \\|\\n((?:          .*\\n?)+)`,
  );
  const match = yml.match(pattern);
  assert.ok(match, `missing script block for phase "${phaseName}" in project.yml`);
  return match[1].replace(/^          /gm, '');
}

test('with-native-lock.sh serializes concurrent invocations', async () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'nomi-lock-test-'));
  const lockFile = path.join(tmpDir, 'native-build.lock');
  const logFile = path.join(tmpDir, 'order.log');
  try {
    const procA = spawnLocked(
      ['sh', '-c', 'echo A:start >> "$1"; sleep 0.25; echo A:end >> "$1"', '--', logFile],
      { NOMI_NATIVE_LOCK_FILE: lockFile },
    );
    await new Promise((resolve) => setTimeout(resolve, 50));
    const procB = spawnLocked(
      ['sh', '-c', 'echo B:start >> "$1"; sleep 0.05; echo B:end >> "$1"', '--', logFile],
      { NOMI_NATIVE_LOCK_FILE: lockFile },
    );

    const [resA, resB] = await Promise.all([procA, procB]);
    assert.equal(resA.code, 0, resA.stderr);
    assert.equal(resB.code, 0, resB.stderr);

    const lines = fs.readFileSync(logFile, 'utf8').trim().split('\n');
    assert.equal(lines.length, 4, `expected 4 log lines, got: ${lines.join(', ')}`);
    const first = lines[0].split(':')[0];
    const second = first === 'A' ? 'B' : 'A';
    assert.ok(
      lines.indexOf(`${first}:end`) < lines.indexOf(`${second}:start`),
      `expected non-overlapping execution, got: ${lines.join(', ')}`,
    );
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('with-native-lock.sh propagates exit code and releases lock on failure', async () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'nomi-lock-exit-'));
  const lockFile = path.join(tmpDir, 'native-build.lock');
  try {
    const failed = await spawnLocked(['sh', '-c', 'exit 42'], {
      NOMI_NATIVE_LOCK_FILE: lockFile,
    });
    assert.equal(failed.code, 42);

    const next = await spawnLocked(['sh', '-c', 'echo ok'], {
      NOMI_NATIVE_LOCK_FILE: lockFile,
    });
    assert.equal(next.code, 0, next.stderr);
    assert.equal(next.stdout.trim(), 'ok');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('with-native-lock.sh does not leak lock FD to detached child processes', async () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'nomi-lock-fd-'));
  const lockFile = path.join(tmpDir, 'native-build.lock');
  let childPid = null;
  try {
    const first = await spawnLocked(
      ['sh', '-c', 'sleep 10 >/dev/null 2>&1 & echo $!'],
      { NOMI_NATIVE_LOCK_FILE: lockFile },
    );
    assert.equal(first.code, 0, first.stderr);
    childPid = Number.parseInt(first.stdout.trim(), 10);
    assert.ok(Number.isInteger(childPid) && childPid > 0, `unexpected pid: ${first.stdout}`);

    const start = Date.now();
    const second = await spawnLocked(['true'], { NOMI_NATIVE_LOCK_FILE: lockFile });
    const elapsedMs = Date.now() - start;
    assert.equal(second.code, 0, second.stderr);
    assert.ok(
      elapsedMs < 2000,
      `expected second locked command to finish quickly without leaked FD, took ${elapsedMs}ms`,
    );
  } finally {
    if (childPid) {
      try {
        process.kill(childPid, 'SIGTERM');
      } catch {
      }
    }
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('Xcode build phases skip indexbuild, serialize Gradle, and parse cleanly', () => {
  const yml = fs.readFileSync(projectYmlPath, 'utf8');
  const pbxproj = fs.readFileSync(pbxprojPath, 'utf8');

  const ymlCompile = extractYmlPhaseScript(yml, 'Compile Kotlin framework');
  const ymlReleaseCheck = extractYmlPhaseScript(yml, 'Require an https backend for release');
  assert.match(ymlCompile, /"indexbuild"\s*=\s*"\$ACTION"/);
  assert.match(
    ymlCompile,
    /\.\/scripts\/with-native-lock\.sh \.\/gradlew :shared:app:embedAndSignAppleFrameworkForXcode \$RUST_FLAG/,
  );
  assert.match(ymlReleaseCheck, /"indexbuild"\s*=\s*"\$ACTION"/);

  const pbxCompile = extractPbxShellScript(pbxproj, 'Compile Kotlin framework');
  const pbxReleaseCheck = extractPbxShellScript(pbxproj, 'Require an https backend for release');
  assert.match(pbxCompile, /"indexbuild"\s*=\s*"\$ACTION"/);
  assert.match(
    pbxCompile,
    /\.\/scripts\/with-native-lock\.sh \.\/gradlew :shared:app:embedAndSignAppleFrameworkForXcode \$RUST_FLAG/,
  );
  assert.match(pbxReleaseCheck, /"indexbuild"\s*=\s*"\$ACTION"/);

  execFileSync('sh', ['-n'], { input: pbxCompile });
  execFileSync('sh', ['-n'], { input: pbxReleaseCheck });
});

test('shared sdk build registers SdkInteropLockService and static library cinterop input', () => {
  assert.ok(fs.existsSync(lockServicePath), 'expected SdkInteropLockService.kt to exist');
  const lockService = fs.readFileSync(lockServicePath, 'utf8');
  assert.match(lockService, /abstract class SdkInteropLockService\b/);
  assert.match(lockService, /class AcquireSdkInteropLockAction\b/);

  const sdkGradle = fs.readFileSync(sdkGradlePath, 'utf8');
  assert.match(sdkGradle, /SdkInteropLockService::class\.java/);
  assert.match(sdkGradle, /usesService\(sdkInteropLock\)/);
  assert.match(sdkGradle, /AcquireSdkInteropLockAction\(sdkInteropLock\)/);
  assert.match(sdkGradle, /inputs\.file\(staticLibrary\)/);
  assert.match(sdkGradle, /\.gradle\/nomi-sdk-interop\.lock/);
  assert.doesNotMatch(sdkGradle, /\.gradle\/native-build\.lock/);
});
