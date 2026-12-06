<script lang="ts">
  // The tables and views, each with its columns. The filter finds tables and columns by name; a click puts the name
  // in the cell being edited, and "Query" adds a cell that selects from the table.
  import type { SchemaTable } from './api.svelte';
  import { catalog, refreshCatalog } from './catalog.svelte';
  import { mainDatabase, quoter } from './completion';
  import TablePeek from './TablePeek.svelte';

  interface Props {
    oninsert: (text: string) => void;
    onquery: (sql: string) => void;
    /** the section is folded to its heading */
    folded?: boolean;
    onfold?: () => void;
  }
  let { oninsert, onquery, folded = false, onfold }: Props = $props();

  let filter = $state('');
  // the table whose first rows show beside the sidebar, and the button it opened from
  let peeking = $state<{ id: string; table: SchemaTable; from: HTMLElement } | null>(null);
  const selectFrom = (t: SchemaTable) => `SELECT *\nFROM ${qualified(t)}\nLIMIT 100;`;
  let open = $state<Record<string, boolean>>({});

  const key = (t: SchemaTable) => `${t.database}.${t.schema}.${t.name}`;
  // a name that is a keyword (`order`) or isn't plain lower case is quoted, so the SQL it makes runs
  const ident = $derived(quoter(catalog.schema.keywords.reserved));
  const main = $derived(mainDatabase(catalog.schema.tables));
  function qualified(t: SchemaTable): string {
    if (t.database === main || t.database === 'temp') return t.schema === 'main' ? ident(t.name) : `${ident(t.schema)}.${ident(t.name)}`;
    return `${ident(t.database)}.${ident(t.schema)}.${ident(t.name)}`;
  }

  // the main database's main schema first, then the others by name; tables by name, case aside
  const byName = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });
  const place = (t: SchemaTable) => (t.database === main ? (t.schema === 'main' ? '' : `\u0001${t.schema}`) : `\u0002${t.database}.${t.schema}`);
  const sorted = $derived(
    [...catalog.schema.tables].sort((a, b) => byName.compare(place(a), place(b)) || byName.compare(a.name, b.name)),
  );
  /** where a table is, for a heading: its schema in the main database, else database.schema */
  const where = (t: SchemaTable) => (t.database === main ? t.schema : `${t.database}.${t.schema}`);

  // a table shows when its name matches, with all its columns, or when columns match, with just those, opened
  const shown = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    return sorted
      .map((t) => {
        if (!q || t.name.toLowerCase().includes(q)) return { table: t, columns: t.columns, found: false };
        const columns = t.columns.filter((c) => c.name.toLowerCase().includes(q));
        return columns.length ? { table: t, columns, found: true } : null;
      })
      .filter((x) => x !== null);
  });
  const total = $derived(catalog.schema.tables.length);
  // with more than one schema, or one that isn't main, each schema gets a heading
  const headed = $derived(new Set(sorted.map(place)).size > 1 || sorted.some((t) => place(t) !== ''));
</script>

<div class="head">
  <h2>
    <button class="fold" type="button" onclick={() => onfold?.()} aria-expanded={!folded} aria-controls="side-tables"
      ><svg class="fchev" class:shut={folded} viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M2 3.5 5 6.5 8 3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>Tables</button>
  </h2>
  <button class="small" type="button" onclick={() => refreshCatalog()} disabled={catalog.loading} title="Read the catalog again">
    {catalog.loading ? '…' : 'Refresh'}
  </button>
</div>
{#if !folded}
  <div id="side-tables">
    {#if total > 0}
      <input type="search" placeholder="Find a table or column" aria-label="Find a table or column" bind:value={filter} id="schema-filter" />
    {/if}
    <ul class="tree" aria-label="Tables and columns">
      {#each shown as { table, columns, found }, i (key(table))}
        {@const id = key(table)}
        {@const expanded = found || !!open[id]}
        {#if headed && (i === 0 || place(shown[i - 1].table) !== place(table))}
          <li class="schema">{where(table)}</li>
        {/if}
        <li>
          <div class="row">
            <button class="chev" type="button" onclick={() => (open[id] = !open[id])} aria-label="Columns of {table.name}" aria-expanded={expanded} aria-controls="columns-{id}" disabled={found}>
              {expanded ? '▾' : '▸'}
            </button>
            <button class="name" type="button" onclick={() => oninsert(qualified(table))} title="Insert {qualified(table)}">
              <span class="kind" title={table.view ? 'view' : 'table'}>{table.view ? 'V' : 'T'}</span>
              {table.name}
            </button>
            {#if table.database !== 'temp'}
              <button
                class="query peekb"
                class:on={peeking?.id === id}
                type="button"
                aria-label="First rows of {table.name}"
                aria-expanded={peeking?.id === id}
                title="Show the first rows of {table.name}"
                onclick={(e) => (peeking = peeking?.id === id ? null : { id, table, from: e.currentTarget })}
                ><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M1.5 8s2.5-4.5 6.5-4.5S14.5 8 14.5 8 12 12.5 8 12.5 1.5 8 1.5 8Z" fill="none" stroke="currentColor" stroke-width="1.4" /><circle cx="8" cy="8" r="2" fill="currentColor" /></svg></button>
            {/if}
            <button class="query" type="button" onclick={() => onquery(selectFrom(table))} aria-label="Add a cell that selects from {table.name}" title="Add a cell that selects from {table.name}">Query</button>
          </div>
          {#if expanded}
            <ul id="columns-{id}" aria-label="Columns of {table.name}">
              {#each columns as c (c.name)}
                <li>
                  <button class="col" type="button" onclick={() => oninsert(ident(c.name))} title="Insert {c.name}">
                    <span>{c.name}</span><span class="type">{c.type.toLowerCase()}</span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </li>
      {:else}
        <li class="empty">
          {#if catalog.error}Can't read the catalog: {catalog.error}{:else if filter}No table or column matches.{:else}No tables yet.{/if}
        </li>
      {/each}
    </ul>
  </div>
{/if}
{#if peeking}
  {#key peeking.id}
    <TablePeek
      table={peeking.table}
      from={peeking.from}
      onquery={() => {
        const t = peeking!.table;
        peeking = null;
        onquery(selectFrom(t));
      }}
      onclose={() => (peeking = null)} />
  {/key}
{/if}

<style>
  .head { display: flex; align-items: center; justify-content: space-between; margin: 4px 0 6px; }
  h2 { font: 600 13px Inter, system-ui, sans-serif; color: var(--mute); margin: 0; }
  .small { font: 500 13px Inter, sans-serif; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 6px; padding: 3px 10px; cursor: pointer; }
  .small:hover { border-color: var(--ink); }
  input { width: 100%; font: 16px Inter, system-ui, sans-serif; padding: 6px 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); color: var(--ink); margin-bottom: 8px; }
  .tree, .tree ul { list-style: none; margin: 0; padding: 0; }
  .tree { margin-bottom: 4px; }
  .tree ul { padding-left: 22px; }
  .row { display: flex; align-items: center; }
  button { border: 0; background: none; color: var(--ink); font: inherit; cursor: pointer; border-radius: 6px; }
  button:hover:not(:disabled) { background: var(--active); }
  button:focus-visible { outline: 2px solid var(--kw); }
  .chev { width: 22px; height: 28px; color: var(--mute); flex: none; padding: 0; }
  .chev:disabled { cursor: default; }
  .name { flex: 1; min-width: 0; text-align: left; padding: 5px 6px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .kind { display: inline-grid; place-items: center; width: 16px; height: 16px; border-radius: 4px; font: 600 10px var(--mono); background: var(--active); color: var(--mute); margin-right: 4px; }
  .schema { font: 600 11.5px Inter, system-ui, sans-serif; color: var(--mute); padding: 8px 6px 2px; letter-spacing: 0.02em; }
  .fold { display: flex; align-items: center; gap: 6px; color: inherit; padding: 2px 4px 2px 2px; margin-left: -2px; border-radius: 4px; }
  .fold:hover:not(:disabled) { background: none; color: var(--ink); }
  .fchev { flex: none; transition: transform 0.12s; }
  .fchev.shut { transform: rotate(-90deg); }
  .query { font-size: 12px; color: var(--mute); padding: 4px 6px; opacity: 0; }
  .row:hover .query, .query:focus-visible, .peekb.on { opacity: 1; }
  .peekb { display: grid; place-items: center; padding: 4px 5px; }
  .peekb.on { color: var(--cell-on-bar); }
  .col { width: 100%; display: flex; justify-content: space-between; gap: 8px; padding: 3px 6px; font: 12.5px var(--mono); text-align: left; }
  .col span:first-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .type { color: var(--type); flex: none; font-size: 11.5px; }
  .empty { color: var(--mute); font-size: 13px; padding: 4px 8px; }
  @media (hover: none) { .query { opacity: 1; } }
</style>
