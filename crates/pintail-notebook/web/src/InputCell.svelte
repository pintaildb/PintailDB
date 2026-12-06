<script lang="ts">
  // An input cell: a value SQL cells read as `$name`. Text, a number, a date, true or false, or one of the values of
  // a query. Changing it runs the cells that read it again (the page does, through `oncommit`).
  import { onMount, tick } from 'svelte';
  import { closeResult, readChoices, run, type InputSpec } from './api.svelte';
  import { columnOf } from './format';
  import { cellName } from './notebook';

  interface Props {
    name: string | undefined;
    value: string;
    spec: InputSpec;
    /** the cells that read `$name`, and theirs */
    users: number;
    autofocus?: boolean;
    /** with autofocus: the name, made up, opens to be changed */
    nameFirst?: boolean;
    nameTaken: (name: string) => boolean;
    onname: (name: string) => void;
    onspec: (spec: InputSpec) => void;
    /** a new value, to keep and to run the cells that read it with */
    oncommit: (value: string) => void;
    onfocus: () => void;
    onleave?: (direction: 'up' | 'down') => void;
  }
  let { name, value, spec, users, autofocus = false, nameFirst = false, nameTaken, onname, onspec, oncommit, onfocus, onleave }: Props = $props();

  const uid = Math.random().toString(36).slice(2, 8);
  let control = $state<HTMLInputElement | HTMLSelectElement>();
  // svelte-ignore state_referenced_locally
  let draft = $state(value);
  $effect(() => {
    draft = value;
  });

  export function focus() {
    control?.focus();
  }

  // the name, edited in place as a SQL cell's
  let naming = $state(false);
  let nameDraft = $state('');
  let nameProblem = $state<string | null>(null);
  let nameInput = $state<HTMLInputElement>();
  async function editName() {
    nameDraft = name ?? '';
    nameProblem = null;
    naming = true;
    await tick();
    nameInput?.select();
  }
  function commitName(): boolean {
    const draft = nameDraft.trim().replace(/^\$/, '');
    const problem = cellName(draft) ?? (draft.toLowerCase() !== name?.toLowerCase() && nameTaken(draft) ? 'Another cell has this name' : null);
    if (problem) {
      nameProblem = problem;
      return false;
    }
    naming = false;
    if (draft !== name) onname(draft);
    return true;
  }

  function commit(next: string) {
    if (next === value) return;
    oncommit(next);
  }

  const NUMBER = /^-?(\d+\.?\d*|\.\d+)$/;
  const badNumber = $derived(spec.type === 'number' && draft.trim() !== '' && !NUMBER.test(draft.trim()));
  /** Keeps what is typed, unless it is no number where one is wanted. */
  function commitDraft() {
    if (badNumber) return;
    commit(spec.type === 'text' ? draft : draft.trim());
  }

  function setType(type: InputSpec['type']) {
    const next: InputSpec = type === 'choice' ? { type, sql: spec.sql ?? '' } : { type };
    onspec(next);
    // a value of the old kind would be refused as one of the new
    if (type === 'number' && value !== '' && !NUMBER.test(value)) oncommit('');
    else if (type === 'date' && value !== '' && !/^\d{4}-\d{2}-\d{2}$/.test(value)) oncommit('');
    else if (type === 'boolean' && value !== 'true' && value !== 'false') oncommit('false');
    if (type === 'choice' && spec.sql) loadChoices(spec.sql);
  }

  // a choice: the values of the first column of a query, read on the notebook's connection
  let choices = $state<string[] | null>(null);
  let choiceProblem = $state<string | null>(null);
  let loading = $state(false);
  // the query has more values than are listed
  let more = $state(false);
  const NUMERIC = /^(TINYINT|SMALLINT|INTEGER|BIGINT|HUGEINT|UTINYINT|USMALLINT|UINTEGER|UBIGINT|UHUGEINT|FLOAT|REAL|DOUBLE|DECIMAL.*)$/;
  // svelte-ignore state_referenced_locally
  let sqlDraft = $state(spec.sql ?? '');
  const LIMIT = 1000;
  async function loadChoices(sql: string) {
    if (!sql.trim()) {
      choices = null;
      choiceProblem = null;
      return;
    }
    loading = true;
    try {
      // on a connection of their own, so a cell's open result stays open; a query of the notebook's temporary tables
      // or views (which only its connection sees) runs there instead
      const aside = await readChoices(sql);
      if (aside.ok || !/does not exist/.test(aside.error.message)) {
        if (!aside.ok) {
          choiceProblem = aside.error.error;
          choices = null;
          return;
        }
        choices = aside.values;
        more = aside.more;
        choiceProblem = null;
        const of: InputSpec['of'] = aside.type === 'DATE' ? 'date' : NUMERIC.test(aside.type) ? 'number' : 'text';
        if (of !== spec.of || sql !== spec.sql) onspec({ type: 'choice', sql, of });
        return;
      }
      const outcome = await run(sql, `choices-${uid}-${Date.now()}`, LIMIT);
      if (!outcome.ok) {
        choiceProblem = outcome.error.error;
        choices = null;
        return;
      }
      const { table, done, id } = outcome.page;
      if (!done) closeResult(id);
      const field = table.schema.fields[0];
      if (!field) {
        choiceProblem = 'The query gives no column';
        choices = null;
        return;
      }
      const column = columnOf(field);
      const values = new Set<string>();
      for (const batch of table.batches) {
        const data = batch.data.children[0];
        for (let i = 0; i < batch.numRows; i++) {
          const text = (column.full ?? column.text)(data, i);
          if (text !== null) values.add(text);
        }
      }
      choices = [...values];
      more = !done;
      choiceProblem = null;
      const of: InputSpec['of'] = /^DATE$/.test(column.type) ? 'date' : column.numeric && !/E/i.test(choices.join('')) ? 'number' : 'text';
      if (of !== spec.of || sql !== spec.sql) onspec({ type: 'choice', sql, of });
    } catch (e) {
      choiceProblem = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    if (spec.type === 'choice' && spec.sql) loadChoices(spec.sql);
    if (autofocus) {
      if (!name || nameFirst) editName();
      else focus();
    }
  });

  function leave(e: KeyboardEvent) {
    if ((e.key === 'ArrowUp' || e.key === 'ArrowDown') && e.altKey) {
      e.preventDefault();
      onleave?.(e.key === 'ArrowUp' ? 'up' : 'down');
    }
  }

  const label = $derived(name ? `$${name}` : 'Input');
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="input" onfocusin={onfocus} onkeydown={leave}>
  <div class="chead">
    <span class="kind">Input</span>
    {#if naming}
      <span class="naming">
        <span class="dollar" aria-hidden="true">$</span>
        <input
          bind:this={nameInput}
          bind:value={nameDraft}
          class:bad={!!nameProblem}
          aria-label="Name of the input"
          aria-invalid={!!nameProblem}
          aria-describedby={nameProblem ? `name-problem-${uid}` : undefined}
          placeholder="name"
          spellcheck="false"
          autocomplete="off"
          oninput={() => (nameProblem = null)}
          onkeydown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              if (commitName()) focus();
            } else if (e.key === 'Escape') {
              e.preventDefault();
              e.stopPropagation();
              if (name) naming = false;
            }
          }}
          onblur={() => {
            if (!commitName() && name) naming = false;
          }} />
        {#if nameProblem}<span class="problem" id="name-problem-{uid}" role="alert">{nameProblem}</span>{/if}
      </span>
    {:else}
      <button
        type="button"
        class="name"
        class:set={!!name}
        onclick={editName}
        aria-label={name ? `Rename $${name}` : 'Name the input'}
        title={name ? `SQL cells read this value as $${name}. Click to rename` : 'Name the input, so SQL cells read it as $name'}>{name ? `$${name}` : '+ name'}</button>
    {/if}
    <label class="type">
      <span class="sr">Kind of {label}</span>
      <select value={spec.type} onchange={(e) => setType((e.currentTarget as HTMLSelectElement).value as InputSpec['type'])}>
        <option value="text">Text</option>
        <option value="number">Number</option>
        <option value="date">Date</option>
        <option value="boolean">True or false</option>
        <option value="choice">Choice from a query</option>
      </select>
    </label>
    <span class="users" title="SQL cells that read {label}, and the cells that read theirs: they run again when it changes">
      {#if !name}{:else if users === 0}No cell reads ${name} yet{:else}{users === 1 ? 'Runs 1 cell' : `Runs ${users} cells`} when it changes{/if}
    </span>
  </div>
  <div class="body">
    {#if spec.type === 'choice'}
      <div class="from">
        <label for="choices-{uid}">Values of</label>
        <input
          id="choices-{uid}"
          class="sql"
          bind:value={sqlDraft}
          placeholder="SELECT DISTINCT region FROM sales ORDER BY 1"
          spellcheck="false"
          autocomplete="off"
          onkeydown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              loadChoices(sqlDraft);
            }
          }}
          onchange={() => loadChoices(sqlDraft)} />
        <button type="button" class="btn" onclick={() => loadChoices(sqlDraft)} disabled={loading || !sqlDraft.trim()} title="Read the values again">{loading ? 'Reading…' : 'Read'}</button>
      </div>
      {#if choiceProblem}<p class="problem" role="alert">{choiceProblem}</p>{/if}
      <select
        bind:this={control}
        aria-label="Value of {label}"
        value={draft}
        disabled={!choices}
        onchange={(e) => commit((e.currentTarget as HTMLSelectElement).value)}>
        <option value="">{choices ? '(none)' : 'Write the query, then pick a value'}</option>
        {#if draft && choices && !choices.includes(draft)}<option value={draft}>{draft} (not among the values)</option>{/if}
        {#each choices ?? [] as c (c)}<option value={c}>{c}</option>{/each}
      </select>
      {#if choices && more}<span class="mute">the first {choices.length} values</span>{/if}
    {:else if spec.type === 'boolean'}
      <label class="check">
        <input bind:this={control} type="checkbox" checked={draft === 'true'} onchange={(e) => commit(String((e.currentTarget as HTMLInputElement).checked))} />
        {label}
      </label>
    {:else}
      <input
        bind:this={control}
        class="value"
        class:num={spec.type === 'number'}
        type={spec.type === 'number' ? 'text' : spec.type}
        inputmode={spec.type === 'number' ? 'decimal' : undefined}
        aria-label="Value of {label}"
        aria-invalid={badNumber}
        placeholder={spec.type === 'number' ? 'a number' : spec.type === 'text' ? 'a value' : undefined}
        spellcheck="false"
        autocomplete="off"
        bind:value={draft}
        onkeydown={(e) => {
          if (e.key === 'Enter') {
            e.preventDefault();
            commitDraft();
          } else if (e.key === 'Escape') {
            draft = value;
          }
        }}
        onchange={commitDraft} />
      {#if badNumber}
        <span class="problem" role="alert">Digits, with a - or a . if any</span>
      {/if}
    {/if}
  </div>
</div>

<style>
  .input { font-size: 13px; }
  .chead { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-bottom: 1px solid var(--line); color: var(--mute); flex-wrap: wrap; }
  .kind { font: 600 11.5px Inter, system-ui, sans-serif; text-transform: uppercase; letter-spacing: 0.04em; }
  .name { border: 1px dashed var(--line); background: none; color: var(--mute); font: 12px var(--mono); padding: 1px 8px; border-radius: 999px; cursor: pointer; }
  .name:hover { color: var(--ink); border-color: var(--mute); }
  .name.set { border-style: solid; color: var(--ink); background: var(--panel); }
  .name:focus-visible, .naming input:focus-visible, select:focus-visible, .value:focus-visible, .sql:focus-visible { outline: 2px solid var(--kw); outline-offset: 1px; }
  .naming { display: inline-flex; align-items: center; gap: 4px; }
  .naming .dollar { font: 12px var(--mono); color: var(--ink); }
  .naming input { font: 12px var(--mono); width: 14ch; padding: 2px 8px; border: 1px solid var(--line); border-radius: 999px; background: var(--bg); color: var(--ink); }
  .naming input.bad { border-color: var(--err); }
  .problem { color: var(--err); font-size: 12px; margin: 0; }
  .type select { font: 12px Inter, system-ui, sans-serif; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--ink); padding: 2px 4px; }
  .users { font-size: 12px; }
  .body { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 10px; }
  .value, .body > select { font: 13.5px var(--mono); border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--ink); padding: 5px 8px; min-width: 16ch; max-width: 100%; }
  .value.num { text-align: right; width: 16ch; }
  .value[aria-invalid='true'] { border-color: var(--err); }
  .from { display: flex; align-items: center; gap: 8px; flex: 1 1 100%; color: var(--mute); }
  .sql { flex: 1; font: 12.5px var(--mono); border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--ink); padding: 4px 8px; min-width: 0; }
  .btn { font: 500 12.5px Inter, system-ui, sans-serif; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 6px; padding: 3px 10px; cursor: pointer; }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .check { display: inline-flex; align-items: center; gap: 6px; font: 13px var(--mono); color: var(--ink); }
  .mute { color: var(--mute); font-size: 12px; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
