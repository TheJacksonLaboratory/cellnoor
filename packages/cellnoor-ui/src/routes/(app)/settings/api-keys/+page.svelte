<script lang="ts">
	import { invalidate } from '$app/navigation';
	import { cellnoorClient, errorMessage, MUTABLE_DATA, mutate } from '#lib/client.ts';
	import { endOfDay } from '#lib/filters/utils.ts';
	import ListRow from '#lib/ListRow.svelte';
	import MutationInput from '#lib/MutationInput.svelte';
	import SidebarLayout from '#lib/SidebarLayout.svelte';
	import Time from '#lib/Time.svelte';
	import { toast } from '#lib/toasts.svelte.ts';
	import type { ApiKeyUpdate, SavedApiKeyRecord } from 'cellnoor-client/cellnoor-types.ts';

	let { data } = $props();

	const { apiKeys, botAccountNames, people } = $derived(data);

	let secret = $state<string>();

	const ownedBy = (ownerId: string) => {
		const botAccountName = botAccountNames.get(ownerId) ?? people.get(ownerId)?.name;
		return botAccountName ? `Belongs to ${botAccountName}` : '';
	};

	async function createApiKey(e: SubmitEvent & { currentTarget: HTMLFormElement }) {
		e.preventDefault();

		const form = e.currentTarget;
		const fields = new FormData(form);
		const expiresOn = fields.get('expires_on') as string;

		const { data: apiKey, error } = await cellnoorClient.POST('/api-keys', {
			body: {
				description: (fields.get('description') as string) || null,
				owner_id: (fields.get('owner_id') as string) || null,
				expires_at: expiresOn ? endOfDay(expiresOn) : null
			}
		});

		if (error) {
			toast(errorMessage(error), false);
			return;
		}

		secret = apiKey.secret;
		form.reset();
		await invalidate(MUTABLE_DATA);
		toast('Created', true);
	}

	function updateApiKey(
		{ id, description, expires_at }: SavedApiKeyRecord,
		changes: Partial<ApiKeyUpdate>
	) {
		return cellnoorClient.PUT('/api-keys/{id}', {
			params: { path: { id } },
			body: { description, expires_at, ...changes }
		});
	}
</script>

<svelte:head>
	<title>API keys · cellnoor</title>
</svelte:head>

<h1 class="title">API keys</h1>

<SidebarLayout>
	{#snippet sidebar()}
		<form class="panel" onsubmit={createApiKey}>
			<h2 class="panel-header">New API key</h2>
			<div class="stack panel-body">
				<label class="field">
					<span class="label">Description</span>
					<input class="input" name="description" />
				</label>
				<label class="field">
					<span class="label">For bot account</span>
					<select class="input" name="owner_id">
						<option selected></option>
						{#each botAccountNames as [id, name] (id)}
							<option value={id}>{name}</option>
						{/each}
					</select>
				</label>
				<label class="field">
					<span class="label">Expires on</span>
					<input class="input" type="date" name="expires_on" />
				</label>
				<div>
					<button class="button">Create API key</button>
				</div>
			</div>
		</form>
	{/snippet}

	{#if secret}
		<div class="panel panel-body">
			Your API key is <code>{secret}</code>. It will disappear once you leave or refresh this page.
		</div>
	{/if}

	{#if apiKeys.length}
		<ul class="divided">
			{#each apiKeys as key (key.id)}
				<ListRow title={key.description ?? key.id}>
					<div class="muted">
						{ownedBy(key.owner_id)} · Created
						<Time datetime={key.created_at} /> ·
						{#if key.expires_at}
							Expires <Time datetime={key.expires_at} />
						{:else}
							Never expires
						{/if}
					</div>
					<MutationInput
						label="Description"
						save={(description) => updateApiKey(key, { description })}
					/>
					<MutationInput
						label="Expires on"
						type="date"
						save={(date) => updateApiKey(key, { expires_at: endOfDay(date) })}
					/>
					<div>
						<button
							class="button"
							onclick={() => {
								if (confirm(`Delete API key "${key.description ?? key.id}"?`)) {
									mutate(
										cellnoorClient.DELETE('/api-keys/{id}', { params: { path: { id: key.id } } }),
										'Deleted'
									);
								}
							}}
						>
							Delete API key
						</button>
					</div>
				</ListRow>
			{/each}
		</ul>
	{:else}
		<p>No API keys.</p>
	{/if}
</SidebarLayout>

<style>
	h1 {
		margin-block-end: var(--space-lg);
	}

	code {
		font-weight: bold;
	}
</style>
