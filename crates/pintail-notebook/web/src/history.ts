// The queries run in this browser, newest first, kept in localStorage.

import { store } from './notebook';

export interface Ran {
  sql: string;
  /** ms since 1970 */
  at: number;
  ok: boolean;
  /** rows read so far, when it gave rows */
  rows?: number;
  /** the result had more rows than were read */
  more?: boolean;
  /** what a statement did, in place of rows: "10,066 rows changed", "done" */
  summary?: string;
  /** stopped with Stop: not an error */
  stopped?: boolean;
  ms: number;
  notebook: string | null;
}

const KEY = 'pintail-notebook-history';
const MAX = 200;

let listeners: Array<(list: Ran[]) => void> = [];

export function history(): Ran[] {
  return store.get<Ran[]>(KEY, []);
}

/** The longest query kept; a longer one isn't kept, as it would crowd out the rest (and the Untitled notebook). */
const MAX_SQL = 20_000;
/** About how much of the browser's storage the history may take, in characters. */
const MAX_TOTAL = 1_000_000;

export function remember(ran: Ran) {
  if (ran.sql.length > MAX_SQL) return;
  const list = history().filter((r) => r.sql !== ran.sql);
  list.unshift(ran);
  list.length = Math.min(list.length, MAX);
  let total = 0;
  const kept = list.filter((r) => (total += r.sql.length + 80) <= MAX_TOTAL);
  keep(kept);
}

export function onHistory(listener: (list: Ran[]) => void): () => void {
  listeners.push(listener);
  return () => (listeners = listeners.filter((l) => l !== listener));
}

function keep(list: Ran[]) {
  store.set(KEY, list);
  for (const listener of listeners) listener(list);
}

/** Takes one query out of the history. */
export function forget(ran: Ran) {
  keep(history().filter((r) => !(r.at === ran.at && r.sql === ran.sql)));
}

/** Empties the history. */
export function clearHistory() {
  keep([]);
}
