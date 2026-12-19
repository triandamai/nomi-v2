pub const BOOT_SCRIPT_MJS: &str = r#"import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, statSync, unlinkSync, writeFileSync } from 'node:fs';
import { extname, join, normalize, resolve } from 'node:path';

const APP_DIR = '/app';
const STAMP_FILE = join(APP_DIR, '.nomi-publish-id');
const PORT = Number(process.env.PORT || 3000);
const HOST = '0.0.0.0';
const PUBLISH_ID = process.env.NOMI_PUBLISH_ID || '';
const ARTIFACT_URL = process.env.NOMI_ARTIFACT_URL || '';
const ARTIFACT_TOKEN = process.env.NOMI_ARTIFACT_TOKEN || '';
const ENTRYPOINT = process.env.NOMI_ENTRYPOINT || '';
const STATIC_DIR = process.env.NOMI_STATIC_DIR || '.';

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.gif': 'image/gif',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.webmanifest': 'application/manifest+json; charset=utf-8',
};

function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

async function runCmd(cmd, args) {
  await new Promise((res, rej) => {
    const child = spawn(cmd, args, { stdio: 'inherit' });
    child.on('error', rej);
    child.on('exit', (code) => {
      if (code === 0) res();
      else rej(new Error(`${cmd} exited with code ${code}`));
    });
  });
}

async function ensureArtifact() {
  if (!ARTIFACT_URL || !PUBLISH_ID) return;
  mkdirSync(APP_DIR, { recursive: true });
  if (existsSync(STAMP_FILE)) {
    const existing = readFileSync(STAMP_FILE, 'utf8').trim();
    if (existing === PUBLISH_ID) return;
  }
  const headers = ARTIFACT_TOKEN ? { Authorization: `Bearer ${ARTIFACT_TOKEN}` } : {};
  let lastErr;
  for (let attempt = 1; attempt <= 3; attempt++) {
    const tmp = '/tmp/nomi-artifact.tar.gz';
    try {
      const resp = await fetch(ARTIFACT_URL, { headers });
      if (!resp.ok) throw new Error(`artifact fetch HTTP ${resp.status}`);
      const buf = Buffer.from(await resp.arrayBuffer());
      writeFileSync(tmp, buf);
      rmSync(APP_DIR, { recursive: true, force: true });
      mkdirSync(APP_DIR, { recursive: true });
      await runCmd('tar', ['-xzf', tmp, '-C', APP_DIR]);
      writeFileSync(STAMP_FILE, PUBLISH_ID);
      if (existsSync(tmp)) unlinkSync(tmp);
      return;
    } catch (err) {
      if (existsSync(tmp)) {
        try { unlinkSync(tmp); } catch {}
      }
      lastErr = err;
      if (attempt < 3) await sleep(attempt * 1000);
    }
  }
  throw lastErr;
}

function startStaticServer() {
  const root = resolve(APP_DIR, STATIC_DIR);
  const server = createServer((req, res) => {
    const rawUrl = (req.url || '/').split('?')[0];
    if (req.method !== 'GET' && req.method !== 'HEAD') {
      res.writeHead(405, { 'content-type': 'text/plain; charset=utf-8' });
      res.end('Method Not Allowed');
      return;
    }
    let decoded = '/';
    try {
      decoded = decodeURIComponent(rawUrl);
    } catch {
      res.writeHead(400);
      res.end('Bad Request');
      return;
    }
    const safePath = normalize(decoded).replace(/^(\.\.(\/|\\|$))+/, '');
    let candidate = resolve(root, `.${safePath}`);
    if (candidate !== root && !candidate.startsWith(`${root}/`)) {
      res.writeHead(403);
      res.end('Forbidden');
      return;
    }
    if (existsSync(candidate) && statSync(candidate).isDirectory()) {
      candidate = join(candidate, 'index.html');
    } else if (!existsSync(candidate) && !extname(candidate)) {
      const htmlCand = `${candidate}.html`;
      candidate = existsSync(htmlCand) ? htmlCand : join(root, 'index.html');
    }
    if (!existsSync(candidate) || !statSync(candidate).isFile()) {
      const fallback = join(root, 'index.html');
      if (!existsSync(fallback)) {
        res.writeHead(404, { 'content-type': 'text/plain; charset=utf-8' });
        res.end('Not Found');
        return;
      }
      candidate = fallback;
    }
    const ext = extname(candidate).toLowerCase();
    const contentType = MIME[ext] || 'application/octet-stream';
    const immutable = rawUrl.startsWith('/_app/immutable/') || rawUrl.startsWith('/assets/');
    const cacheControl =
      ext === '.html' ? 'no-cache' : immutable ? 'public, max-age=31536000, immutable' : 'public, max-age=3600';
    res.writeHead(200, { 'content-type': contentType, 'cache-control': cacheControl });
    if (req.method === 'HEAD') {
      res.end();
      return;
    }
    res.end(readFileSync(candidate));
  });
  server.listen(PORT, HOST, () => {
    console.log(`nomi static server listening on http://${HOST}:${PORT}`);
  });
  const shutdown = () => server.close(() => process.exit(0));
  process.on('SIGTERM', shutdown);
  process.on('SIGINT', shutdown);
}

async function main() {
  await ensureArtifact();
  if (ENTRYPOINT) {
    const entryPath = resolve(APP_DIR, ENTRYPOINT);
    if (existsSync(entryPath)) {
      const child = spawn('node', [entryPath], {
        cwd: APP_DIR,
        stdio: 'inherit',
        env: { ...process.env, HOST, PORT: String(PORT) },
      });
      const forward = (sig) => {
        if (!child.killed) child.kill(sig);
      };
      process.on('SIGTERM', () => forward('SIGTERM'));
      process.on('SIGINT', () => forward('SIGINT'));
      child.on('exit', (code) => process.exit(code ?? 0));
      return;
    }
  }
  startStaticServer();
}

main().catch((err) => {
  console.error('nomi boot failed:', err);
  process.exit(1);
});
"#;
