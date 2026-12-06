// The notebook in the page: its cells, and small helpers around them.

import type { CellKind, CellView, NotebookCell, NotebookFile } from './api.svelte';
import type { Aggregate, ChartKind, Stack } from './chart';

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
    cells: cells.map(({ id, kind, source, collapsed, view, name }) => {
      // only what is folded, and nothing when nothing is
      const folded = { ...(collapsed?.source ? { source: true } : {}), ...(collapsed?.output ? { output: true } : {}) };
      const shown = kind === 'sql' ? cleanView(view) : null;
      const named = kind === 'sql' && name && cellName(name) === null ? { name } : {};
      return { id, kind, source, ...(Object.keys(folded).length ? { collapsed: folded } : {}), ...(shown ? { view: shown } : {}), ...named };
    }),
  };
}

/** Why `name` can't name a cell (null when it can): a plain SQL name, as the server takes. */
export function cellName(name: string): string | null {
  if (!name) return 'A name is needed';
  if (name.length > 63) return 'At most 63 characters';
  if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) return 'Letters, digits and _, not starting with a digit';
  return null;
}

const AGGREGATES = ['none', 'sum', 'avg', 'count', 'min', 'max'];
const KINDS = ['auto', 'column', 'bar', 'line', 'area', 'scatter', 'pie'];
const STACKS = ['none', 'normal', 'percent'];

/** A cell's view as far as it makes sense (a file may have been written by hand, or by a later version): the parts
 * that don't are dropped, and null when nothing is left. */
export function cleanView(view: unknown): CellView | null {
  if (!view || typeof view !== 'object') return null;
  const v = view as Record<string, unknown>;
  const out: CellView = {};
  if (v.tab === 'chart' || v.tab === 'plan') out.tab = v.tab;
  const c = v.chart as Record<string, unknown> | undefined;
  const place = (n: unknown) => Number.isInteger(n) && (n as number) >= 0;
  if (
    c &&
    typeof c === 'object' &&
    place(c.x) &&
    Array.isArray(c.y) &&
    c.y.every(place) &&
    AGGREGATES.includes(c.aggregate as string) &&
    KINDS.includes(c.kind as string) &&
    typeof c.of === 'string' &&
    (c.by === undefined || c.by === null || place(c.by)) &&
    (c.stack === undefined || STACKS.includes(c.stack as string))
  ) {
    out.chart = {
      x: c.x as number,
      y: c.y as number[],
      aggregate: c.aggregate as Aggregate,
      kind: c.kind as ChartKind,
      by: (c.by as number | null | undefined) ?? null,
      ...(c.stack ? { stack: c.stack as Stack } : {}),
      of: c.of,
    };
  }
  return Object.keys(out).length ? out : null;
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
