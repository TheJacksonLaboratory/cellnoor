<script lang="ts">
	import { page } from '$app/state';
</script>

<svelte:head>
	<title>Error · cellnoor</title>
</svelte:head>

<div class="stack">
	<h1 class="title">{page.error?.message}</h1>
	{#if page.error?.error}
		<pre class="panel panel-body"><code>{JSON.stringify(page.error.error, null, 2)}</code></pre>
	{/if}
</div>

<style>
	pre {
		margin: 0;
		overflow-x: auto;
	}
</style>
