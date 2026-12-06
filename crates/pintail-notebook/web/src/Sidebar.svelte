<script lang="ts">
  // The notebooks in the folder, the tables and their columns, and the queries run in this browser. Each section
  // folds by its heading; the page keeps which are folded.
  import { onMount } from 'svelte';
  import type { Listed } from './api.svelte';
  import type { Ran } from './history';
  import { store } from './notebook';
  import SchemaTree from './SchemaTree.svelte';

  interface Props {
    dir: string;
    notebooks: Listed[];
    current: string | null;
    /** list the Untitled notebook: it is open, or this browser keeps cells of it */
    untitled: boolean;
    onuntitled: () => void;
    history: Ran[];
    onopen: (path: string) => void;
    onnew: () => void;
    /** read the folder's notebooks again */
    onrefresh: () => void;
    oninsert: (sql: string) => void;
    /** a table or column name, for the cell being edited */
    onname: (text: string) => void;
  }
  let { dir, notebooks, current, untitled, onuntitled, history, onopen, onnew, onrefresh, oninsert, onname }: Props = $props();

  const FOLDED = 'pintail-notebook-folded';
  type Section = 'notebooks' | 'tables' | 'history';
  let folded = $state<Record<Section, boolean>>({ notebooks: false, tables: false, history: false, ...store.get(FOLDED, {}) });
  function fold(section: Section) {
    folded[section] = !folded[section];
    store.set(FOLDED, $state.snapshot(folded));
  }

  let filter = $state('');
  const shown = $derived(
    filter.trim() ? history.filter((r) => r.sql.toLowerCase().includes(filter.trim().toLowerCase())) : history,
  );
  const when = new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
  const oneLine = (sql: string) => sql.replace(/\s+/g, ' ').trim();
  const count = new Intl.NumberFormat();
  /** what the run gave: its rows, what a statement did, stopped, or error */
  function outcome(r: Ran): string {
    if (r.stopped) return 'stopped';
    if (!r.ok) return 'error';
    if (r.summary) return r.summary;
    if (r.rows === undefined) return 'done';
    return `${count.format(r.rows)}${r.more ? '+' : ''} ${r.rows === 1 && !r.more ? 'row' : 'rows'}`;
  }

  // a notebook is its name; its folder follows, muted, and is cut first; how long ago it changed is on the right
  const folderName = $derived(dir.split(/[\\/]/).filter(Boolean).pop() ?? dir);
  function parts(path: string): { name: string; folder: string } {
    const at = path.lastIndexOf('/');
    return { name: path.slice(at + 1).replace(/\.pnb$/, ''), folder: at < 0 ? '' : path.slice(0, at) };
  }
  let now = $state(Date.now());
  onMount(() => {
    const tick = setInterval(() => (now = Date.now()), 60_000);
    return () => clearInterval(tick);
  });
  const day = new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric' });
  const dayYear = new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
  const full = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });
  function age(seconds: number): string {
    if (!seconds) return '';
    const ms = seconds * 1000;
    const minutes = Math.floor((now - ms) / 60_000);
    if (minutes < 1) return 'now';
    if (minutes < 60) return `${minutes} min`;
    if (minutes < 24 * 60) return `${Math.floor(minutes / 60)} h`;
    return new Date(ms).getFullYear() === new Date(now).getFullYear() ? day.format(ms) : dayYear.format(ms);
  }
</script>

{#snippet chevron(shut: boolean)}
  <svg class="chev" class:shut viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M2 3.5 5 6.5 8 3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
{/snippet}

<aside class="side">
  <section>
    <div class="head">
      <h2>
        <button class="fold" type="button" onclick={() => fold('notebooks')} aria-expanded={!folded.notebooks} aria-controls="side-notebooks">{@render chevron(folded.notebooks)}Notebooks</button>
      </h2>
      <span class="tools">
        <button class="small icon" type="button" onclick={onrefresh} aria-label="Read the notebook list again" title="Read the folder again (it is also read when you come back to the page)">↻</button>
        <button class="small" type="button" onclick={onnew}>New</button>
      </span>
    </div>
    {#if !folded.notebooks}
      <div id="side-notebooks">
        <p class="dir" title={dir}>in <span>{folderName}</span></p>
        <ul class="list nb">
          {#if untitled}
            <li>
              <button type="button" class:active={current === null} onclick={onuntitled} title="Kept in this browser, not in a file">
                <span class="name">Untitled</span> <span class="folder">(unsaved)</span>
              </button>
            </li>
          {/if}
          {#each notebooks as n (n.path)}
            {@const p = parts(n.path)}
            <li>
              <button
                type="button"
                class:active={n.path === current}
                onclick={() => onopen(n.path)}
                title="{n.path}{n.modified ? `\nChanged ${full.format(n.modified * 1000)}` : ''}">
                <span class="name">{p.name}</span> <span class="folder">{p.folder}</span> <span class="age">{age(n.modified)}</span>
              </button>
            </li>
          {:else}
            {#if !untitled}<li class="empty">No notebooks here yet.</li>{/if}
          {/each}
        </ul>
      </div>
    {/if}
  </section>

  <section>
    <SchemaTree oninsert={onname} onquery={oninsert} folded={folded.tables} onfold={() => fold('tables')} />
  </section>

  <section>
    <div class="head">
      <h2>
        <button class="fold" type="button" onclick={() => fold('history')} aria-expanded={!folded.history} aria-controls="side-history">{@render chevron(folded.history)}History</button>
      </h2>
    </div>
    {#if !folded.history}
      <div id="side-history">
        <input type="search" placeholder="Filter queries" aria-label="Filter history" bind:value={filter} id="history-filter" />
        <ul class="list hist">
          {#each shown.slice(0, 100) as r (r.at + r.sql)}
            <li>
              <button type="button" onclick={() => oninsert(r.sql)} title="Add as a new cell:&#10;{r.sql}">
                <span class="q" class:bad={!r.ok && !r.stopped}>{oneLine(r.sql)}</span>
                <span class="when">{when.format(r.at)} · {outcome(r)}</span>
              </button>
            </li>
          {:else}
            <li class="empty">{filter ? 'No query matches.' : 'Queries you run show here.'}</li>
          {/each}
        </ul>
      </div>
    {/if}
  </section>
</aside>

<style>
  .side { border-right: 1px solid var(--line); background: var(--panel); padding: 14px 12px; overflow-y: auto; font-size: 14px; }
  section { margin-bottom: 14px; }
  .head { display: flex; align-items: center; justify-content: space-between; margin: 4px 0 6px; }
  h2 { font: 600 13px Inter, system-ui, sans-serif; color: var(--mute); margin: 0; }
  /* the heading folds its section */
  .fold { display: flex; align-items: center; gap: 6px; border: 0; background: none; color: inherit; font: inherit; padding: 2px 4px 2px 2px; margin-left: -2px; border-radius: 4px; cursor: pointer; }
  .fold:hover { color: var(--ink); }
  .fold:focus-visible { outline: 2px solid var(--kw); }
  .chev { flex: none; transition: transform 0.12s; }
  .chev.shut { transform: rotate(-90deg); }
  .dir { font-size: 12px; color: var(--mute); margin: 0 0 6px 18px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dir span { font-family: var(--mono); font-size: 11.5px; }
  .list { list-style: none; margin: 0 0 4px; padding: 0; }
  .list button { width: 100%; text-align: left; border: 0; background: none; color: var(--ink); font: inherit; padding: 6px 8px; border-radius: 6px; cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; display: block; }
  .list button:hover { background: var(--active); }
  .list button:focus-visible { outline: 2px solid var(--kw); }
  /* the open notebook: the blue of the selected cell */
  .list button.active { background: var(--cell-on-cursor-line); box-shadow: inset 3px 0 0 var(--cell-on-bar); }
  .nb button { display: flex; align-items: baseline; gap: 6px; }
  /* the name takes what it needs; the folder gets what is left, so it is cut first */
  .nb .name { flex: 0 1 auto; overflow: hidden; text-overflow: ellipsis; }
  .nb .folder { flex: 1 1 0; overflow: hidden; text-overflow: ellipsis; color: var(--mute); font-size: 12px; }
  /* a long name still leaves the start of its folder in view */
  .nb .folder:not(:empty) { min-width: 4.5em; }
  .nb .age { flex: none; color: var(--mute); font-size: 11.5px; font-variant-numeric: tabular-nums; }
  .empty { color: var(--mute); font-size: 13px; padding: 4px 8px; }
  .hist .q { display: block; font: 12.5px var(--mono); overflow: hidden; text-overflow: ellipsis; }
  .hist .q.bad { color: var(--err); }
  .hist .when { display: block; font-size: 11.5px; color: var(--mute); }
  input { width: 100%; font: 16px Inter, system-ui, sans-serif; padding: 6px 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); color: var(--ink); margin-bottom: 8px; }
  .small { font: 500 13px Inter, sans-serif; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 6px; padding: 3px 10px; cursor: pointer; }
  .small:hover { border-color: var(--ink); }
  .tools { display: flex; gap: 4px; }
  .small.icon { padding: 3px 7px; }
</style>
