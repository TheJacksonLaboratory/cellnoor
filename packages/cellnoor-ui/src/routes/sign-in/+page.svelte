<script lang="ts">
	import { page } from '$app/state';
	import { authClient } from '#lib/auth.ts';

	const signInWithMicrosoft = () =>
		authClient.signIn.social({
			provider: 'microsoft',
			callbackURL: page.url.searchParams.get('redirect_to') ?? '/'
		});
</script>

<svelte:head>
	<title>Sign in · cellnoor</title>
</svelte:head>

<main>
	<h1 class="brand">cellnoor</h1>
	<button class="button" onclick={signInWithMicrosoft}>Sign in with Microsoft</button>
</main>

<style>
	main {
		display: grid;
		place-content: center;
		justify-items: center;
		gap: var(--space-lg);
		min-block-size: 100dvh;
	}

	.brand {
		margin: 0;
		color: var(--color-accent);
		font-family: var(--font-display);
		font-size: 2.5rem;
	}
</style>
