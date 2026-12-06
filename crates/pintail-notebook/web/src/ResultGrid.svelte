<script lang="ts">
  // The rows of a result, drawn only where they are in view (rows and columns both), so millions of rows or a
  // thousand columns scroll as smoothly as ten. Near the end of the rows it has, it asks for more (`onmore`) until
  // the result is done. Once the scrollbar stands for the rows in proportion, a scrollbar left at the bottom would
  // ask for more forever: then each scroll asks for one page at most, and a button for the next.
  import type { Table } from 'apache-arrow';
  import { columnOf, real, type Column } from './format';

  interface Props {
    table: Table;
    done: boolean;
    loading: boolean;
    onmore: () => void;
    /** what the table is, for screen readers */
    label?: string;
    /** the height chosen with the handle, which the cell keeps over a run again; null: the default */
    height?: number | null;
    /** how many columns are out of view to the right, for the cell to say */
    hiddenRight?: number;
  }
  let { table, done, loading, onmore, label = 'Result', height: chosen = $bindable(null), hiddenRight = $bindable(0) }: Props = $props();

  const ROW = 28;
  const HEAD = 44;
  // ten rows to start, so a SELECT * isn't a screen high; the handle under the grid makes it taller
  const DEFAULT_HEIGHT = HEAD + 10 * ROW + 2;
  const MIN_HEIGHT = HEAD + 3 * ROW + 2;
  const OVERSCAN = 8;
  const OVERSCAN_COLUMNS = 2;
  // browsers cap an element's height at about 16.7 million px (600,000 rows of 28 px); past MAX_SCROLL the scrollbar
  // stands for the rows in proportion instead of one pixel a pixel
  const MAX_SCROLL = 8_000_000;

  let scrollTop = $state(0);
  let scrollLeft = $state(0);
  // a scroll since the last page was asked for
  let scrolled = $state(false);
  let viewWidth = $state(1200);

  const columns: Column[] = $derived(table.schema.fields.map(columnOf));
  const rowCount = $derived(table.numRows);
  // where each chunk starts, to find a row's chunk
  const starts = $derived.by(() => {
    const out: number[] = [];
    let at = 0;
    for (const batch of table.batches) {
      out.push(at);
      at += batch.numRows;
    }
    return out;
  });

  function chunkOf(row: number): number {
    let lo = 0;
    let hi = starts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (starts[mid] <= row) lo = mid;
      else hi = mid - 1;
    }
    return lo;
  }

  function text(column: number, row: number): string | null {
    const chunk = chunkOf(row);
    const data = table.batches[chunk].data.children[column];
    return columns[column].text(data, row - starts[chunk]);
  }

  // How a column of numbers shows in the grid (the text the chart and the tooltip read stays as it is): a REAL or
  // DOUBLE column with the same number of decimals on every row, as many as its values need once rounded to 12
  // significant digits (3,151,307.81, not 3151307.81000001; a REAL to its shortest text), and the thousands of floats and decimals grouped.
  // Integers aren't grouped: they are often ids and years.
  const MAX_DECIMALS = 10;
  const decimalsOf = $derived.by(() =>
    columns.map((c, ci): number | null => {
      if (!c.float) return null;
      let most = 0;
      for (let r = 0; r < Math.min(rowCount, 200); r++) {
        const chunk = chunkOf(r);
        const data = table.batches[chunk].data.children[ci];
        const at = r - starts[chunk];
        if (!data.getValid(at)) continue;
        const v = c.float(data, at);
        if (!Number.isFinite(v) || v === 0) continue;
        // too big or too small for plain decimals: shown as the engine writes them
        if (Math.abs(v) >= 1e15 || Math.abs(v) < 1e-6) return null;
        const text = c.single ? real(v) : String(Number(v.toPrecision(12)));
        if (text.includes('e')) return null;
        most = Math.max(most, text.split('.')[1]?.length ?? 0);
      }
      return Math.min(most, MAX_DECIMALS);
    }),
  );
  const numberFormats = $derived(
    decimalsOf.map((d) => (d === null ? null : new Intl.NumberFormat(undefined, { minimumFractionDigits: d, maximumFractionDigits: d }))),
  );
  const grouping = new Intl.NumberFormat();
  const groupSign = grouping.formatToParts(1000).find((p) => p.type === 'group')?.value ?? ',';
  const decimalSign = grouping.formatToParts(1.5).find((p) => p.type === 'decimal')?.value ?? '.';

  /** what the grid shows for a value: `text`, with the column's decimals and grouping for numbers */
  function shown(column: number, row: number): string | null {
    const raw = text(column, row);
    if (raw === null) return null;
    const c = columns[column];
    const format = numberFormats[column];
    if (format && c.float) {
      const chunk = chunkOf(row);
      const v = c.float(table.batches[chunk].data.children[column], row - starts[chunk]);
      return Number.isFinite(v) ? format.format(v) : raw;
    }
    if (c.decimal) {
      const [whole, fraction] = raw.split('.');
      const grouped = whole.replace(/\B(?=(\d{3})+(?!\d))/g, groupSign);
      return fraction === undefined ? grouped : `${grouped}${decimalSign}${fraction}`;
    }
    return raw;
  }

  /** the value in full, for its tooltip */
  function fullText(column: number, row: number): string {
    const full = columns[column].full;
    if (!full) return text(column, row) ?? 'NULL';
    const chunk = chunkOf(row);
    return full(table.batches[chunk].data.children[column], row - starts[chunk]) ?? 'NULL';
  }

  // widths from the head and the first rows, in px
  const widths = $derived.by(() => {
    const sample = Math.min(rowCount, 200);
    return columns.map((c, ci) => {
      let longest = Math.max(c.name.length, c.type.length * 0.85);
      for (let r = 0; r < sample; r++) longest = Math.max(longest, (shown(ci, r) ?? 'NULL').length);
      return Math.round(Math.min(380, Math.max(72, longest * 7.6 + 26)));
    });
  });
  const fmt = new Intl.NumberFormat();
  const numberWidth = $derived(Math.max(44, fmt.format(rowCount).length * 8 + 22));
  // where each column starts, after the row numbers
  const lefts = $derived.by(() => {
    const out = [0];
    for (const w of widths) out.push(out[out.length - 1] + w);
    return out;
  });
  const totalWidth = $derived(numberWidth + lefts[lefts.length - 1]);
  // the columns in view, and a few either side
  const firstColumn = $derived.by(() => {
    let c = 0;
    while (c < widths.length && lefts[c + 1] <= scrollLeft) c++;
    return Math.max(0, c - OVERSCAN_COLUMNS);
  });
  const lastColumn = $derived.by(() => {
    let c = firstColumn;
    while (c < widths.length && lefts[c] < scrollLeft + viewWidth) c++;
    return Math.min(widths.length, c + OVERSCAN_COLUMNS);
  });
  const shownColumns = $derived(Array.from({ length: lastColumn - firstColumn }, (_, i) => firstColumn + i));
  // the height that shows every row
  const fit = $derived(HEAD + Math.max(rowCount, 1) * ROW + 2);
  const height = $derived(Math.min(fit, chosen ?? DEFAULT_HEIGHT));
  // the tallest the handle makes it: every row, but no taller than the window
  const tallest = () => Math.max(MIN_HEIGHT, Math.min(fit, window.innerHeight - 120));
  const resizable = $derived(fit > MIN_HEIGHT);
  function resize(to: number) {
    chosen = Math.round(Math.max(MIN_HEIGHT, Math.min(tallest(), to)));
  }
  let drag: { y: number; from: number } | null = null;
  function handleDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    drag = { y: e.clientY, from: height };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function handleMove(e: PointerEvent) {
    if (drag) resize(drag.from + e.clientY - drag.y);
  }
  function handleKeys(e: KeyboardEvent) {
    const to = e.key === 'ArrowDown' ? height + 3 * ROW : e.key === 'ArrowUp' ? height - 3 * ROW : e.key === 'Home' ? MIN_HEIGHT : e.key === 'End' ? tallest() : null;
    if (to === null) return;
    e.preventDefault();
    resize(to);
  }
  const bodyHeight = $derived(Math.min(rowCount * ROW, MAX_SCROLL));
  // the row at the top of the view, fractional; one pixel a pixel until the rows outgrow MAX_SCROLL
  const topRow = $derived.by(() => {
    if (rowCount * ROW <= MAX_SCROLL) return scrollTop / ROW;
    const view = height - HEAD;
    const range = Math.max(1, bodyHeight + HEAD - height);
    return Math.min(1, scrollTop / range) * Math.max(0, rowCount - view / ROW);
  });
  const first = $derived(Math.max(0, Math.floor(topRow) - OVERSCAN));
  const last = $derived(Math.min(rowCount, Math.ceil(topRow + height / ROW) + OVERSCAN));
  // where the first drawn row goes, so that row topRow sits at the top of the view
  const offset = $derived(scrollTop - (topRow - first) * ROW);
  const visible = $derived(Array.from({ length: Math.max(0, last - first) }, (_, i) => first + i));

  // columns cut off at either edge: a shadow there says there is more, and the cell says how many to the right
  const moreLeft = $derived(scrollLeft > 0);
  $effect(() => {
    const edge = scrollLeft + viewWidth - numberWidth + 1;
    let n = 0;
    for (let c = lefts.length - 2; c >= 0 && lefts[c + 1] > edge; c--) n++;
    hiddenRight = n;
  });

  const proportional = $derived(rowCount * ROW > MAX_SCROLL);
  $effect(() => {
    if (done || loading || last < rowCount - 400) return;
    if (proportional && !scrolled) return;
    scrolled = false;
    onmore();
  });
</script>

<div class="wrap">
<div class="frame">
<!-- the table scrolls itself: it takes focus so the keyboard can scroll it (arrows, Page Up/Down, Home/End) -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  class="grid"
  style:height="{height}px"
  bind:clientWidth={viewWidth}
  onscroll={(e) => {
    const grid = e.currentTarget as HTMLElement;
    if (grid.scrollTop !== scrollTop) scrolled = true;
    scrollTop = grid.scrollTop;
    scrollLeft = grid.scrollLeft;
  }}
  role="table" aria-label={label} aria-rowcount={rowCount + 1} aria-colcount={columns.length + 1} tabindex="0">
  <div class="inner" style:width="{totalWidth}px" style:height="{HEAD + bodyHeight}px">
    <div class="head" style:height="{HEAD}px" role="row" aria-rowindex="1">
      <div class="num" style:width="{numberWidth}px" role="columnheader" aria-colindex="1"><span class="sr">Row</span></div>
      <div class="gap" style:width="{lefts[firstColumn]}px"></div>
      {#each shownColumns as ci (ci)}
        {@const c = columns[ci]}
        <div class="th" class:right={c.numeric} style:width="{widths[ci]}px" role="columnheader" aria-colindex={ci + 2} title="{c.name} {c.type}">
          <span class="name">{c.name}</span><span class="type">{c.type}</span>
        </div>
      {/each}
    </div>
    <div class="rows" style:transform="translateY({offset}px)">
      {#each visible as r (r)}
        <div class="row" role="row" aria-rowindex={r + 2} style:height="{ROW}px">
          <div class="num" style:width="{numberWidth}px" role="rowheader" aria-colindex="1">{fmt.format(r + 1)}</div>
          <div class="gap" style:width="{lefts[firstColumn]}px"></div>
          {#each shownColumns as ci (ci)}
            {@const c = columns[ci]}
            {@const value = shown(ci, r)}
            <div class="td" class:right={c.numeric} class:null={value === null} style:width="{widths[ci]}px" role="cell" aria-colindex={ci + 2} title={c.full || c.decimal ? fullText(ci, r) : (value ?? 'NULL')}>
              {value ?? 'NULL'}
            </div>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>
<div class="edge left" class:on={moreLeft} style:left="{numberWidth + 1}px"></div>
<div class="edge right" class:on={hiddenRight > 0}></div>
</div>
{#if resizable}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="handle"
    role="separator"
    aria-orientation="horizontal"
    aria-label="Table height"
    aria-valuemin={MIN_HEIGHT}
    aria-valuemax={fit}
    aria-valuenow={height}
    tabindex="0"
    title="Drag to resize · double-click to fit the rows"
    onpointerdown={handleDown}
    onpointermove={handleMove}
    onpointerup={() => (drag = null)}
    onpointercancel={() => (drag = null)}
    ondblclick={() => resize(height >= tallest() ? DEFAULT_HEIGHT : tallest())}
    onkeydown={handleKeys}></div>
{/if}
</div>
{#if !done && proportional}
  <div class="more">
    {fmt.format(rowCount)} rows loaded; scroll down or ask for more.
    <button type="button" onclick={onmore} disabled={loading}>{loading ? 'Loading…' : 'Load more'}</button>
  </div>
{/if}

<style>
  .wrap { width: fit-content; max-width: 100%; }
  .frame { position: relative; }
  .grid { width: fit-content; max-width: 100%; overflow: auto; border: 1px solid var(--line); border-radius: 8px; position: relative; font-size: 13px; outline: none; }
  .grid:focus-visible { border-color: var(--ink); }
  .inner { position: relative; }
  .head { position: sticky; top: 0; z-index: 2; display: flex; background: var(--panel); border-bottom: 1px solid var(--line); }
  .rows { position: absolute; top: 44px; left: 0; will-change: transform; }
  .row { display: flex; border-bottom: 1px solid var(--line); }
  .row:hover { background: var(--active); }
  .th, .td, .num { flex: none; padding: 0 10px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .th { display: flex; flex-direction: column; justify-content: center; border-right: 1px solid var(--line); }
  .th.right { align-items: flex-end; }
  .name { font-weight: 600; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .type { font: 11px var(--mono); color: var(--mute); }
  .td { line-height: 28px; font-variant-numeric: tabular-nums; border-right: 1px solid var(--line); }
  .td.right { text-align: right; }
  .td.null { color: var(--mute); font-style: italic; }
  .num { line-height: 28px; color: var(--mute); text-align: right; font-variant-numeric: tabular-nums; border-right: 1px solid var(--line); position: sticky; left: 0; background: var(--bg); z-index: 1; }
  .head .num { background: var(--panel); }
  .gap { flex: none; }
  .more { display: flex; align-items: center; gap: 10px; font-size: 13px; color: var(--mute); padding: 6px 2px 0; }
  .more button { font: 500 13px Inter, system-ui, sans-serif; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 6px; padding: 3px 10px; cursor: pointer; }
  .more button:disabled { opacity: 0.5; cursor: default; }
  /* a soft shadow on an edge with columns past it */
  .edge { position: absolute; top: 1px; bottom: 1px; width: 18px; pointer-events: none; opacity: 0; transition: opacity 0.15s; z-index: 3; }
  .edge.on { opacity: 1; }
  .edge.left { background: linear-gradient(to right, light-dark(rgb(0 0 0 / 0.12), rgb(0 0 0 / 0.55)), transparent); }
  .edge.right { right: 1px; border-radius: 0 7px 7px 0; background: linear-gradient(to left, light-dark(rgb(0 0 0 / 0.12), rgb(0 0 0 / 0.55)), transparent); }
  /* the grip under the grid: drag it, or arrows when focused */
  .handle { height: 10px; margin-top: 1px; cursor: ns-resize; touch-action: none; display: grid; place-items: center; border-radius: 4px; outline: none; }
  .handle::after { content: ''; width: 36px; height: 3px; border-radius: 2px; background: var(--line); transition: background 0.12s; }
  .handle:hover::after, .handle:focus-visible::after { background: var(--mute); }
  .handle:focus-visible { box-shadow: 0 0 0 2px var(--kw); }
  @media (prefers-reduced-motion: reduce) { .edge, .handle::after { transition: none; } }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
