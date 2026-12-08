<script lang="ts">
  // A run cell: runs another notebook of the folder, its SQL cells in order, on this notebook's connection, so the
  // views its named cells make (and its tables) are there for the cells after this one. Its inputs keep the values
  // saved in it, unless this cell gives others; a value written $name is this notebook's input of that name.
  import { onMount } from 'svelte';
  import { cancel, readNotebook, runNotebook, type NotebookRun } from './api.svelte';
  import { newId, paramsOf } from './notebook';

  interface Props {
    /** the notebook to run, as a path in the folder; '' when none is picked yet */
    path: string;
    args: Record<string, string>;
    /** the notebooks of the folder */
    notebooks: string[];
    /** this notebook's path; null for Untitled */
    current: string | null;
    autofocus?: boolean;
    onpath: (path: string) => void;
    onargs: (args: Record<string, string>) => void;
    onopen: (path: string) => void;
    onfocus: () => void;
    onrunning: (running: boolean) => void;
    onleave?: (direction: 'up' | 'down') => void;
  }
  let { path, args, notebooks, current, autofocus = false, onpath, onargs, onopen, onfocus, onrunning, onleave }: Props = $props();

  const uid = Math.random().toString(36).slice(2, 8);
  let picker = $state<HTMLSelectElement>();
  // the inputs of the notebook picked, with their saved values; null while read, or when it can't be
  let inputs = $state<{ name: string; type: string; value: string | null }[] | null>(null);
  let readProblem = $state<string | null>(null);
  let outcome = $state<NotebookRun | null>(null);
  let failed = $state<string | null>(null);
  let running = $state(false);
  let runId: string | null = null;

  export function focus() {
    picker?.focus();
  }
  onMount(() => {
    if (autofocus) focus();
  });

  // the inputs of the notebook picked, read again when another is picked
  $effect(() => {
    const target = path;
    inputs = null;
    readProblem = null;
    if (!target) return;
    readNotebook(target)
      .then((read) => {
        if (target !== path) return;
        if (!read) readProblem = `There is no notebook ${target}.`;
        else inputs = paramsOf(read.notebook.cells);
      })
      .catch((e) => {
        if (target === path) readProblem = e instanceof Error ? e.message : String(e);
      });
  });

  const others = $derived(notebooks.filter((p) => p !== current));
  const ran = $derived(outcome ? outcome.steps.filter((s) => s.kind !== 'notebook') : []);
  const views = $derived(outcome ? outcome.steps.filter((s) => s.view && s.depth === 0).map((s) => s.view!) : []);
  const total = $derived(outcome ? outcome.steps.filter((s) => s.depth === 0).reduce((n, s) => n + s.ms, 0) : 0);

  function setArg(name: string, value: string) {
    const next = { ...args };
    if (value === '') delete next[name];
    else next[name] = value;
    onargs(next);
  }

  /** Runs the notebook; true when every cell of it ran. */
  export async function run(): Promise<boolean> {
    if (!path) {
      failed = 'Pick the notebook to run.';
      outcome = null;
      return false;
    }
    if (running) return false;
    const id = newId();
    runId = id;
    running = true;
    failed = null;
    onrunning(true);
    try {
      const answer = await runNotebook(path, args, current, id);
      outcome = answer;
      return !answer.error;
    } catch (e) {
      outcome = null;
      failed = e instanceof Error ? e.message : String(e);
      return false;
    } finally {
      runId = null;
      running = false;
      onrunning(false);
    }
  }
  export function stop() {
    if (runId) cancel(runId);
  }
  /** Why the last run failed, in a few words. */
  export function problem(): string | null {
    if (failed) return failed;
    const e = outcome?.error;
    if (!e) return null;
    return e.kind === 'Interrupt' ? 'stopped' : e.cell ? `cell ${e.cell} of ${e.path}` : e.message;
  }
  export function hasOutput(): boolean {
    return !!outcome || !!failed;
  }
  export function clear() {
    outcome = null;
    failed = null;
  }

  function keys(e: KeyboardEvent) {
    if (e.key === 'Enter' && (e.shiftKey || e.ctrlKey || e.metaKey) && !e.altKey) {
      e.preventDefault();
      run();
    } else if ((e.key === 'ArrowUp' || e.key === 'ArrowDown') && e.altKey && onleave) {
      e.preventDefault();
      onleave(e.key === 'ArrowUp' ? 'up' : 'down');
    }
  }
  const cellsText = (n: number) => (n === 1 ? '1 cell' : `${n} cells`);
  const where = (e: NonNullable<NotebookRun['error']>) =>
    e.cell ? `cell ${e.cell} of ${e.path}${e.line ? `, line ${e.line}${e.column ? `, column ${e.column}` : ''}` : ''}` : e.path;
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="runcell" onfocusin={onfocus} onkeydown={keys}>
  <div class="chead">
    <span class="kind">Run notebook</span>
    <label class="pick">
      <span class="sr">Notebook to run</span>
      <select bind:this={picker} value={path} onchange={(e) => onpath((e.currentTarget as HTMLSelectElement).value)}>
        <option value="">{others.length ? 'Pick a notebook…' : 'No other notebook in the folder'}</option>
        {#if path && !others.includes(path)}<option value={path}>{path} (not found)</option>{/if}
        {#each others as p (p)}<option value={p}>{p}</option>{/each}
      </select>
    </label>
    {#if path && others.includes(path)}
      <button type="button" class="link" onclick={() => onopen(path)} title="Open {path} in place of this notebook">Open</button>
    {/if}
    {#if running}
      <button type="button" class="btn" onclick={stop}>Stop</button>
    {:else}
      <button type="button" class="btn run" onclick={run} disabled={!path} title="Run its cells in order (Shift+Enter)">▶ Run</button>
    {/if}
  </div>
  {#if path}
    <div class="body">
      {#if readProblem}
        <p class="problem" role="alert">{readProblem}</p>
      {:else if inputs === null}
        <p class="mute">Reading {path}…</p>
      {:else if inputs.length === 0}
        <p class="mute">It has no inputs. Its named cells become views the cells below can read.</p>
      {:else}
        <p class="mute" id="args-{uid}">Its inputs: leave one empty to keep the value saved in it, or write <code>$name</code> for an input of this notebook.</p>
        <div class="args" role="group" aria-describedby="args-{uid}">
          {#each inputs as input (input.name)}
            <label class="arg">
              <span class="argname">${input.name}</span>
              <input
                type="text"
                value={args[input.name] ?? ''}
                placeholder={input.value === null ? 'NULL' : input.value || "''"}
                aria-label="Value for ${input.name}"
                spellcheck="false"
                autocomplete="off"
                onchange={(e) => setArg(input.name, (e.currentTarget as HTMLInputElement).value)} />
              <span class="argtype">{input.type}</span>
            </label>
          {/each}
          {#each Object.keys(args).filter((a) => !inputs!.some((i) => i.name === a)) as gone (gone)}
            <span class="problem">${gone} is no input of {path} <button type="button" class="link" onclick={() => setArg(gone, '')}>Remove</button></span>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
  {#if failed}
    <p class="out problem" role="alert">{failed}</p>
  {:else if outcome}
    <div class="out" role="status">
      {#if outcome.error}
        <p class="problem">
          {outcome.error.kind === 'Interrupt' ? 'Stopped' : 'Failed'} at {where(outcome.error)}: {outcome.error.message}
          {#if outcome.error.cell && outcome.error.path !== current}
            <button type="button" class="link" onclick={() => onopen(outcome!.error!.path)}>Open {outcome.error.path}</button>
          {/if}
        </p>
      {:else}
        <p>
          Ran {cellsText(ran.length)} of {path} in {total} ms{#if views.length}; the cells below can read{#each views as v, i (v)}{i ? ', ' : ' '}<code>{v}</code>{/each}{/if}.
        </p>
      {/if}
      {#if outcome.steps.length}
        <details>
          <summary>The cells it ran</summary>
          <ol class="steps">
            {#each outcome.steps as s, i (i)}
              <li style:padding-left="{s.depth * 16}px">
                <span class="where">{s.path} · cell {s.cell}</span>
                <span>{s.kind === 'notebook' ? 'runs a notebook' : s.kind === 'query' ? 'a query' : 'a statement'}{#if s.view}, view <code>{s.view}</code>{/if}</span>
                <span class="ms">{s.ms} ms</span>
              </li>
            {/each}
          </ol>
        </details>
      {/if}
    </div>
  {/if}
</div>

<style>
  .runcell { font-size: 13px; }
  .chead { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-bottom: 1px solid var(--line); color: var(--mute); flex-wrap: wrap; }
  .kind { font: 600 11.5px Inter, system-ui, sans-serif; text-transform: uppercase; letter-spacing: 0.04em; }
  .pick select { font: 12.5px var(--mono); border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--ink); padding: 3px 6px; max-width: 40ch; }
  select:focus-visible, .arg input:focus-visible, .btn:focus-visible, .link:focus-visible { outline: 2px solid var(--kw); outline-offset: 1px; }
  .btn { font: 500 12.5px Inter, system-ui, sans-serif; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 6px; padding: 3px 10px; cursor: pointer; }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .link { border: 0; background: none; color: var(--kw); font: 500 12.5px Inter, system-ui, sans-serif; padding: 2px 4px; cursor: pointer; }
  .link:hover { text-decoration: underline; }
  .body { padding: 8px 10px; display: flex; flex-direction: column; gap: 8px; }
  .body p { margin: 0; }
  .args { display: flex; flex-wrap: wrap; gap: 8px 16px; }
  .arg { display: inline-flex; align-items: center; gap: 6px; }
  .argname { font: 12.5px var(--mono); color: var(--ink); }
  .arg input { font: 13px var(--mono); border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--ink); padding: 4px 8px; width: 16ch; }
  .argtype { font: 11px var(--mono); color: var(--mute); }
  .out { padding: 8px 10px; border-top: 1px solid var(--line); display: flex; flex-direction: column; gap: 6px; }
  .out p { margin: 0; }
  .problem { color: var(--err); font-size: 12.5px; margin: 0; }
  .mute { color: var(--mute); font-size: 12.5px; }
  code { font: 12px var(--mono); background: var(--panel); padding: 0 4px; border-radius: 4px; }
  summary { cursor: pointer; color: var(--mute); font-size: 12.5px; }
  .steps { margin: 6px 0 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 2px; font-size: 12.5px; }
  .steps li { display: flex; gap: 10px; }
  .where { font-family: var(--mono); color: var(--ink); min-width: 18ch; }
  .ms { margin-left: auto; color: var(--mute); font-variant-numeric: tabular-nums; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
