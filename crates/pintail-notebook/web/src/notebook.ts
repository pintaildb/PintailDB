// The notebook in the page: its cells, and small helpers around them.

import type { CellKind, NotebookCell, NotebookFile } from './api.svelte';

export function newId(): string {
  const bytes = new Uint8Array(6);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (b) => b.toString(36).padStart(2, '0')).join('').slice(0, 10);
}

export function newCell(kind: CellKind = 'sql', source = ''): NotebookCell {
  return { id: newId(), kind, source };
}

/** The notebook as its file holds it. `database` is the one it was saved with, which a save keeps; null records the
 * database open now (a new notebook, or one moved to this database). */
export function toFile(cells: NotebookCell[], database: string | null = null): NotebookFile {
  return {
    format: 'pintail-notebook/1',
    database,
    cells: cells.map(({ id, kind, source, collapsed }) => {
      // only what is folded, and nothing when nothing is
      const folded = { ...(collapsed?.source ? { source: true } : {}), ...(collapsed?.output ? { output: true } : {}) };
      return Object.keys(folded).length ? { id, kind, source, collapsed: folded } : { id, kind, source };
    }),
  };
}

/** A path the server takes: ends in .pnb, no leading slash, no `..`. */
export function cleanPath(name: string): string | null {
  let path = name.trim().replace(/\\/g, '/').replace(/^\/+/, '');
  if (!path) return null;
  if (!path.endsWith('.pnb')) path += '.pnb';
  if (path.split('/').some((part) => !part || part === '..' || part.startsWith('.'))) return null;
  return path;
}

/** Storage that may be missing or refuse: read and write never throw. */
export const store = {
  get<T>(key: string, fallback: T): T {
    try {
      const raw = localStorage.getItem(key);
      return raw === null ? fallback : (JSON.parse(raw) as T);
    } catch {
      return fallback;
    }
  },
  /** false when the browser refused (its storage is full): the value then lives as long as the page */
  set(key: string, value: unknown): boolean {
    try {
      localStorage.setItem(key, JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  },
  remove(key: string) {
    try {
      localStorage.removeItem(key);
    } catch {
      // nothing kept to remove
    }
  },
};
