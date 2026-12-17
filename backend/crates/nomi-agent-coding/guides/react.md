# React 19 + Vite (single-page apps)

Use React when the user asks for it, or for a browser-only app (no server, no shared database).
Data can live in `localStorage` or come from a public API. If the app needs a server or a
database, say so and prefer SvelteKit (Nomi's full-stack default) unless the user insists.

`package.json`:
```json
{
  "name": "app",
  "private": true,
  "version": "0.0.0",
  "type": "module",
  "scripts": { "dev": "vite", "build": "tsc -b && vite build", "check": "tsc -b", "preview": "vite preview" },
  "dependencies": { "react": "^19.2.8", "react-dom": "^19.2.8" },
  "devDependencies": {
    "@tailwindcss/vite": "^4.3.0", "@types/node": "^24.13.3", "@types/react": "^19.2.18",
    "@types/react-dom": "^19.2.7", "@vitejs/plugin-react": "^6.1.1", "tailwindcss": "^4.3.0",
    "typescript": "~6.0.2", "vite": "^8.3.0", "@rolldown/binding-wasm32-wasi": "~1.2.14"
  },
  "overrides": { "@napi-rs/wasm-runtime": "1.2.5" }
}
```
For routing add `react-router@^8.4.0` (`createBrowserRouter`, `RouterProvider` from `react-router`).

`vite.config.ts`:
```ts
import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

export default defineConfig({ server: { allowedHosts: ['.on.boat.dev'] }, plugins: [react(), tailwindcss()] })
```

`tsconfig.json` = `{ "files": [], "references": [{ "path": "./tsconfig.app.json" }, { "path": "./tsconfig.node.json" }] }`

`tsconfig.app.json`:
```json
{
  "compilerOptions": {
    "tsBuildInfoFile": "./node_modules/.tmp/tsconfig.app.tsbuildinfo",
    "target": "es2023", "lib": ["ES2023", "DOM"], "module": "esnext", "types": ["vite/client"],
    "skipLibCheck": true, "moduleResolution": "bundler", "allowImportingTsExtensions": true,
    "verbatimModuleSyntax": true, "moduleDetection": "force", "noEmit": true, "jsx": "react-jsx",
    "strict": true, "noUnusedLocals": true, "noUnusedParameters": true, "noFallthroughCasesInSwitch": true
  },
  "include": ["src"]
}
```

`tsconfig.node.json`:
```json
{
  "compilerOptions": {
    "tsBuildInfoFile": "./node_modules/.tmp/tsconfig.node.tsbuildinfo",
    "target": "es2023", "lib": ["ES2023"], "types": ["node"], "skipLibCheck": true,
    "module": "nodenext", "allowImportingTsExtensions": true, "verbatimModuleSyntax": true,
    "moduleDetection": "force", "noEmit": true, "strict": true
  },
  "include": ["vite.config.ts"]
}
```

`index.html` must include default SEO & OpenGraph meta tags (`<title>`, `<meta name="description">`, `og:type`, `og:title`, `og:description`, `og:image` when provided in the brief, and `twitter:card="summary_large_image"`), plus `<div id="root"></div>` and `<script type="module" src="/src/main.tsx"></script>`.
`src/lib/analytics.ts`:
```ts
declare global {
  interface Window { __nomiAnalytics?: { track: (name: string, path?: string) => void } }
}
export function trackEvent(name: string, path?: string): void {
  window.__nomiAnalytics?.track(name, path)
}
```
Nomi automatically wires live page views, referrers, form sends, page load timing, uptime, and JS error tracking on publish (shown in the project Monitor sheet).

`src/main.tsx`:
```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'

createRoot(document.getElementById('root')!).render(<StrictMode><App /></StrictMode>)
```
`src/index.css`: `@import 'tailwindcss';`

Conventions: function components and hooks only; import types with `import type`; import local
files with their extension (`./App.tsx`); keep components in `src/components/`.
