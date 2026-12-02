<script>
  import { onMount } from 'svelte';

  let todos = $state([]);
  let title = $state('');
  let description = $state('');
  let error = $state('');
  let loading = $state(false);

  // Proxied to http://127.0.0.1:4000 by vite.config.js.
  const API = '/api/todos';

  async function load() {
    loading = true;
    error = '';
    try {
      const res = await fetch(API);
      if (!res.ok) throw new Error('load failed: ' + res.status);
      todos = await res.json();
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  async function add() {
    if (!title.trim()) return;
    const res = await fetch(API, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ title, description: description.trim() || null }),
    });
    if (!res.ok) {
      error = 'create failed: ' + res.status;
      return;
    }
    title = '';
    description = '';
    await load();
  }

  async function toggle(todo) {
    await fetch(API + '/' + todo.id, {
      method: 'PUT',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ completed: !todo.completed }),
    });
    await load();
  }

  async function remove(id) {
    await fetch(API + '/' + id, { method: 'DELETE' });
    await load();
  }

  onMount(load);
</script>

<main>
  <h1>Todos</h1>

  <form onsubmit={(e) => { e.preventDefault(); add(); }}>
    <input bind:value={title} placeholder="What needs doing?" />
    <input bind:value={description} placeholder="Details (optional)" />
    <button type="submit">Add</button>
  </form>

  {#if loading}
    <p>Loading…</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else if todos.length === 0}
    <p class="muted">Nothing here yet.</p>
  {:else}
    <ul>
      {#each todos as todo (todo.id)}
        <li>
          <input
            type="checkbox"
            checked={todo.completed}
            onchange={() => toggle(todo)}
          />
          <span class:done={todo.completed}>{todo.title}</span>
          <button onclick={() => remove(todo.id)}>Delete</button>
        </li>
      {/each}
    </ul>
  {/if}
</main>

<style>
  :root {
    color-scheme: light dark;
  }

  main {
    font-family: system-ui, -apple-system, 'Segoe UI', sans-serif;
    max-width: 40rem;
    margin: 2rem auto;
    padding: 0 1rem;
    line-height: 1.5;
  }

  form {
    display: flex;
    gap: 0.5rem;
    margin: 1rem 0;
  }

  input {
    font: inherit;
    padding: 0.4rem 0.6rem;
  }

  ul {
    list-style: none;
    padding: 0;
  }

  li {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    padding: 0.3rem 0;
  }

  .done {
    text-decoration: line-through;
    opacity: 0.6;
  }

  .muted {
    opacity: 0.65;
  }

  .error {
    color: #d33;
  }
</style>
