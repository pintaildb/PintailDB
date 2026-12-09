<script lang="ts">
  // The Chart tab of a result: pick the columns, an aggregate and a kind of chart; FacetViz draws it.
  import type { Table } from 'apache-arrow';
  import { onMount } from 'svelte';
  import { FacetViz } from 'facetviz/core';
  import { theme } from './theme.svelte';
  import { axisOf, columnsOf, plot, suggest, type Aggregate, type ChartKind, type ChartSpec, type Stack } from './chart';
  import { chartOptions, stackWhy as whyNot } from './chartOptions';

  interface Props {
    table: Table;
    done: boolean;
    loading: boolean;
    /** the spec the cell keeps, so a run again keeps the chart */
    spec: ChartSpec | null;
    onspec: (spec: ChartSpec) => void;
    onloadall: () => void;
  }
  let { table, done, loading, spec, onspec, onloadall }: Props = $props();

  const columns = $derived(columnsOf(table));
  const current = $derived(suggest(table, columns, spec));
  const plotted = $derived(current ? plot(table, current) : { error: 'There are no columns to chart.' });
  // stacking needs a kind that stacks and two series or more (more Y columns, or a split)
  const stackWhy = $derived(whyNot(plotted));
  const stack = $derived<Stack>(stackWhy ? 'none' : (current?.stack ?? 'none'));

  let host = $state<HTMLDivElement>();
  let chart: FacetViz | undefined;
  onMount(() => {
    return () => {
      chart?.destroy();
      chart = undefined;
    };
  });

  $effect(() => {
    if (!host || !current || 'error' in plotted) {
      chart?.destroy();
      chart = undefined;
      return;
    }
    const options = chartOptions(table, spec, theme.dark, undefined, theme.palette);
    if (!options) return;
    chart?.destroy();
    chart = new FacetViz(host, options);
  });

  function set(change: Partial<ChartSpec>) {
    if (!current) return;
    const next = { ...current, ...change };
    if (change.x !== undefined) {
      const x = change.x;
      // a column across isn't also plotted up, nor split by
      next.y = next.y.filter((y) => y !== x);
      if (!next.y.length && next.aggregate !== 'count') {
        const other = columns.findIndex((c, i) => c.numeric && i !== x);
        if (other >= 0) next.y = [other];
        else next.aggregate = 'count';
      }
      if (next.by === x) next.by = null;
    }
    if (next.kind === 'pie') {
      // a pie is the slices of one column: not split, one Y
      next.by = null;
      next.y = next.y.slice(0, 1);
    }
    onspec(next);
  }
  function toggleY(index: number) {
    if (!current) return;
    const one = !!current.by || current.kind === 'pie';
    const y = current.y.includes(index) ? current.y.filter((n) => n !== index) : one ? [index] : [...current.y, index];
    set({ y, aggregate: !y.length ? 'count' : current.aggregate === 'count' ? 'none' : current.aggregate });
  }
  // a name twice in the result gets its place after it, to tell the two apart
  const labels = $derived(
    columns.map((c, i) => (columns.some((o, j) => j !== i && o.name === c.name) ? `${c.name} (${i + 1})` : c.name)),
  );
  // totals of the rows loaded so far differ from the result's: said above the chart, not in small print
  const partial = $derived(!done && !!current && current.aggregate !== 'none');

  const aggregates: Aggregate[] = ['none', 'sum', 'avg', 'count', 'min', 'max'];
  const kinds: ChartKind[] = ['auto', 'column', 'bar', 'line', 'area', 'scatter', 'pie'];
  const stacks: [Stack, string][] = [
    ['none', 'side by side'],
    ['normal', 'stacked'],
    ['percent', '100% stacked'],
  ];
  const fmt = new Intl.NumberFormat();
</script>

{#if current}
  <div class="controls">
    <label>
      <span>X</span>
      <select value={current.x} onchange={(e) => set({ x: Number(e.currentTarget.value) })}>
        {#each columns as c, i (i)}<option value={i}>{labels[i]} · {axisOf(c)}</option>{/each}
      </select>
    </label>
    <div class="ys" role="group" aria-label="Y columns">
      <span>Y</span>
      {#each columns.map((c, i) => ({ c, i })).filter(({ c, i }) => c.numeric && i !== current.x) as { i } (i)}
        <button type="button" class="chip" class:on={current.y.includes(i)} aria-pressed={current.y.includes(i)} onclick={() => toggleY(i)}>{labels[i]}</button>
      {:else}
        <span class="none">no number columns</span>
      {/each}
    </div>
    <label>
      <span>Split by</span>
      <select
        value={current.by ?? ''}
        disabled={current.kind === 'pie'}
        title={current.kind === 'pie' ? 'A pie is not split' : undefined}
        onchange={(e) => set({ by: e.currentTarget.value === '' ? null : Number(e.currentTarget.value), y: current.y.slice(0, 1) })}>
        <option value="">nothing</option>
        {#each columns.map((c, i) => ({ c, i })).filter(({ c, i }) => i !== current.x && !c.numeric) as { i } (i)}<option value={i}>{labels[i]}</option>{/each}
      </select>
    </label>
    <label>
      <span>Aggregate</span>
      <select value={current.aggregate} onchange={(e) => set({ aggregate: e.currentTarget.value as Aggregate })}>
        {#each aggregates as a (a)}<option value={a} disabled={a !== 'count' && !current.y.length}>{a === 'none' ? 'none (each row)' : a}</option>{/each}
      </select>
    </label>
    <label>
      <span>Chart</span>
      <select value={current.kind} onchange={(e) => set({ kind: e.currentTarget.value as ChartKind })}>
        {#each kinds as k (k)}<option value={k}>{k}</option>{/each}
      </select>
    </label>
    <label>
      <span>Stack</span>
      <select value={stack} disabled={!!stackWhy} title={stackWhy || undefined} onchange={(e) => set({ stack: e.currentTarget.value as Stack })}>
        {#each stacks as [s, label] (s)}<option value={s}>{label}</option>{/each}
      </select>
    </label>
  </div>
{/if}

{#if partial}
  <p class="warn" role="note">
    These are the {current?.aggregate === 'count' ? 'counts' : `${current?.aggregate}s`} of the {fmt.format(table.numRows)} rows loaded so far, not of the whole result.
    <button type="button" class="link" onclick={onloadall} disabled={loading}>{loading ? 'Loading…' : 'Load all rows'}</button>
  </p>
{/if}
{#if 'error' in plotted}
  <p class="empty">{plotted.error}</p>
{:else}
  <div class="chart" bind:this={host}></div>
{/if}

<p class="note">
  Charted from the {fmt.format(table.numRows)} rows loaded{done ? '' : ', not the whole result'}{!('error' in plotted) && plotted.notes.length ? `; ${plotted.notes.join('; ')}` : ''}.
  {#if !done && !partial}
    <button type="button" class="link" onclick={onloadall} disabled={loading}>{loading ? 'Loading…' : 'Load all rows'}</button>
  {/if}
</p>

<style>
  .controls { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; font-size: 13px; margin-bottom: 8px; }
  label { display: flex; align-items: center; gap: 6px; }
  label > span, .ys > span { color: var(--mute); }
  select { font: 13px Inter, system-ui, sans-serif; padding: 4px 6px; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--ink); max-width: 220px; }
  .ys { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; }
  .chip { font: 12.5px var(--mono); border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 999px; padding: 2px 10px; cursor: pointer; }
  .chip.on { background: var(--chip-on); border-color: var(--chip-on); color: var(--chip-on-ink); }
  .chip:focus-visible, select:focus-visible, .link:focus-visible { outline: 2px solid var(--kw); outline-offset: 1px; }
  .none { color: var(--mute); }
  .chart { height: 360px; border: 1px solid var(--line); border-radius: 8px; overflow: hidden; }
  .empty { color: var(--mute); font-size: 13px; padding: 24px 0; text-align: center; border: 1px dashed var(--line); border-radius: 8px; margin: 0; }
  .warn { font-size: 13px; color: var(--ink); background: var(--errbg); border-radius: 8px; padding: 8px 12px; margin: 0 0 8px; }
  .warn .link { color: var(--err); font-weight: 600; }
  select:disabled { opacity: 0.5; }
  .note { font-size: 12.5px; color: var(--mute); margin: 6px 2px 0; }
  .link { border: 0; background: none; color: var(--kw); cursor: pointer; font: inherit; padding: 0; text-decoration: underline; }
</style>
