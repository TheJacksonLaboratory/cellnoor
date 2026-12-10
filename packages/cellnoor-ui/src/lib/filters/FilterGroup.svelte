<script lang="ts">
	import type { Snippet } from 'svelte';

	let { label, children }: { label: string; children: Snippet } = $props();
</script>

<div class="panel">
	<fieldset>
		<legend class="panel-header">{label}</legend>
		<div class="stack panel-body">
			{@render children()}
		</div>
	</fieldset>
</div>

<style>
	fieldset {
		min-inline-size: 0;
		margin: 0;
		padding: 0;
		border: none;
	}

	legend {
		inline-size: 100%;
	}
</style>
