// The queries run, newest first. The server keeps them in the user's data folder, for every notebook this user runs
// (whatever its port); a server without a data folder leaves them to this browser, in localStorage. What a browser
// kept before the server did is moved to the server once.

import { addHistory, getHistory, putHistory } from './api.svelte';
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
/** The longest query kept; a longer one isn't kept, as it would crowd out the rest. */
const MAX_SQL = 20_000;
/** About how much the history may take, in characters. */
const MAX_TOTAL = 1_000_000;

let list: Ran[] = [];
let server = false;
let listeners: Array<(list: Ran[]) => void> = [];

function show(next: Ran[]) {
  list = next;
  for (const listener of listeners) listener(list);
}

/** The list as this page has it. */
export function history(): Ran[] {
  return list;
}

/** Reads the history: from the server when it keeps it (moving there what this browser kept), else this browser. */
export async function startHistory(keptByServer: boolean) {
  const local = store.get<Ran[]>(KEY, []);
  server = keptByServer;
  if (!server) return show(local);
  try {
    let entries = await getHistory<Ran>();
    if (local.length) {
      entries = await putHistory([...entries, ...local].sort((a, b) => b.at - a.at));
      store.remove(KEY);
    }
    show(entries);
  } catch {
    server = false;
    show(local);
  }
}

/** Reads it again: another notebook of this user may have run queries since. */
export async function refreshHistory() {
  if (!server) return;
  try {
    show(await getHistory<Ran>());
  } catch {
    // the list stays as it was
  }
}

/** The list kept: once each query, the newest first, within the limits. */
function trim(next: Ran[]): Ran[] {
  next.length = Math.min(next.length, MAX);
  let total = 0;
  return next.filter((r) => (total += r.sql.length + 80) <= MAX_TOTAL);
}

function keep(next: Ran[]) {
  show(next);
  if (server) putHistory(next).then(show, () => {});
  else store.set(KEY, next);
}

export function remember(ran: Ran) {
  if (ran.sql.length > MAX_SQL) return;
  show(trim([ran, ...list.filter((r) => r.sql !== ran.sql)]));
  if (server) addHistory(ran).then(show, () => {});
  else store.set(KEY, list);
}

export function onHistory(listener: (list: Ran[]) => void): () => void {
  listeners.push(listener);
  return () => (listeners = listeners.filter((l) => l !== listener));
}

/** Takes one query out of the history. */
export function forget(ran: Ran) {
  keep(list.filter((r) => !(r.at === ran.at && r.sql === ran.sql)));
}

/** Empties the history. */
export function clearHistory() {
  keep([]);
}
