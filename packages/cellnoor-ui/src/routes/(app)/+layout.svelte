<script lang="ts">
	import { authClient } from '#lib/auth.ts';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { toasts } from '#lib/toasts.svelte.ts';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';

	let { children, data } = $props();

	function closeOnNavigation(menu: HTMLElement) {
		// Reading page.url makes this re-run after every navigation
		if (page.url) menu.hidePopover();
	}
</script>

<nav>
	<a class="brand" href={resolve('/(app)')}>cellnoor</a>
	<a href={resolve('/(app)/projects')}>Projects</a>
	<a href={resolve('/(app)/specimens')}>Specimens</a>
	<a href={resolve('/(app)/libraries')}>Libraries</a>

	<button class="plain-button" popovertarget="datasets-menu">
		Datasets <ChevronDown size="1rem" aria-hidden="true" />
	</button>
	<div id="datasets-menu" class="card menu" popover {@attach closeOnNavigation}>
		<a class="menu-item" href={resolve('/(app)/chromium-datasets')}>Chromium</a>
	</div>

	<button class="plain-button" popovertarget="settings-menu">
		Settings <ChevronDown size="1rem" aria-hidden="true" />
	</button>
	<div id="settings-menu" class="card menu" popover {@attach closeOnNavigation}>
		{#if data.canUpdatePeople}
			<a class="menu-item" href={resolve('/(app)/settings/people')}>People</a>
		{/if}
		<a class="menu-item" href={resolve('/(app)/settings/bot-accounts')}>Bot Accounts</a>
		<a class="menu-item" href={resolve('/(app)/settings/api-keys')}>API keys</a>
	</div>

	<a href={resolve('/(app)/feedback')}>Feedback</a>

	<button
		class="button"
		onclick={() =>
			authClient.signOut({ fetchOptions: { onSuccess: () => goto(resolve('/sign-in')) } })}
		>Sign Out</button
	>
</nav>

<main>
	{@render children()}
</main>

<div class="stack toasts" aria-live="polite">
	{#each toasts as t (t)}
		<p class={t.ok ? 'success' : 'error'}>{t.message}</p>
	{/each}
</div>

<style>
	nav,
	main {
		padding-inline: var(--space-md);
	}

	nav {
		position: sticky;
		inset-block-start: 0;
		z-index: 1;
		display: flex;
		align-items: center;
		gap: var(--space-lg);
		block-size: var(--nav-block-size);
		border-block-end: 1px solid var(--color-border);
		background: white;
	}

	.brand {
		margin-inline-end: auto;
		font-family: var(--font-display);
		font-size: 1.5rem;
		font-weight: 700;
	}

	nav > a:not(.brand),
	[popovertarget] {
		color: inherit;

		&:hover {
			color: var(--color-accent);
			text-decoration: none;
		}
	}

	[popovertarget] {
		display: flex;
		align-items: center;
		gap: var(--space-xs);
	}

	[popover] {
		position-area: block-end span-inline-end;
		margin: var(--space-xs) 0 0;
	}

	main {
		max-inline-size: 105rem;
		margin-inline: auto;
		padding-block: var(--space-md) var(--space-2xl);
	}

	.toasts {
		position: fixed;
		inset-block-end: var(--space-lg);
		inset-inline-end: var(--space-lg);
	}

	.error,
	.success {
		margin: 0;
		padding: var(--space-sm) var(--space-md);
		border: 1px solid var(--color-control-border);
		border-radius: var(--radius);
	}

	.error {
		background-color: var(--color-error-background);
	}

	.success {
		background-color: var(--color-success-background);
	}
</style>
