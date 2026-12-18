<script lang="ts">
	import { cellnoorClient, mutate } from '#lib/client.ts';
	import ListRow from '#lib/ListRow.svelte';
	import SidebarLayout from '#lib/SidebarLayout.svelte';
	import Time from '#lib/Time.svelte';

	let { data } = $props();

	const { feedback, isStaff, canDeleteFeedback } = $derived(data);

	async function createFeedback(e: SubmitEvent & { currentTarget: HTMLFormElement }) {
		e.preventDefault();
		const form = e.currentTarget;

		const created = await mutate(
			cellnoorClient.POST('/app-feedback', {
				body: { feedback: new FormData(form).get('feedback') as string }
			}),
			'Thank you for your feedback'
		);

		if (created) {
			form.reset();
		}
	}
</script>

<svelte:head>
	<title>Feedback · cellnoor</title>
</svelte:head>

{#snippet feedbackForm()}
	<form class="panel" onsubmit={createFeedback}>
		<h2 class="panel-header">Leave feedback</h2>
		<div class="stack panel-body">
			<label class="field">
				<span class="label">Feedback</span>
				<textarea class="input" name="feedback" rows="6" required></textarea>
			</label>
			<div>
				<button class="button">Send feedback</button>
			</div>
		</div>
	</form>
{/snippet}

<div class={{ centered: !isStaff }}>
	<h1 class="title">Feedback</h1>

	{#if isStaff}
		<SidebarLayout sidebar={feedbackForm}>
			{#if feedback.length}
				<ul class="divided">
					{#each feedback as entry (entry.id)}
						<ListRow title={entry.creator.name}>
							<div class="muted">
								{#if entry.creator.email}{entry.creator.email} ·{/if}
								Sent <Time datetime={entry.created_at} />
							</div>
							<p class="feedback">{entry.feedback}</p>
							{#if canDeleteFeedback}
								<div>
									<button
										class="button"
										onclick={() => {
											if (confirm(`Delete feedback from ${entry.creator.name}?`)) {
												mutate(
													cellnoorClient.DELETE('/app-feedback/{id}', {
														params: { path: { id: entry.id } }
													}),
													'Deleted'
												);
											}
										}}
									>
										Delete feedback
									</button>
								</div>
							{/if}
						</ListRow>
					{/each}
				</ul>
			{:else}
				<p>No feedback.</p>
			{/if}
		</SidebarLayout>
	{:else}
		{@render feedbackForm()}
	{/if}
</div>

<style>
	h1 {
		margin-block-end: var(--space-lg);
	}

	.centered {
		max-inline-size: 40rem;
		margin-inline: auto;
	}

	textarea {
		padding-block: var(--space-xs);
	}

	.feedback {
		margin: 0;
		white-space: pre-wrap;
	}
</style>
