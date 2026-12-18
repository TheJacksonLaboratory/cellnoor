<script lang="ts">
	import {
		actionValues,
		resourceValues,
		type Action,
		type Permission,
		type Resource
	} from 'cellnoor-client/cellnoor-types.ts';
	import { mutate, type Mutation } from './client.ts';
	import { formatEnum, formatLabel } from './format.ts';

	let {
		permissions,
		grant,
		revoke,
		resources = resourceValues,
		hidden = []
	}: {
		permissions: Permission[];
		grant: (permissions: Permission[]) => Mutation;
		revoke: (permissions: Permission[]) => Mutation;
		resources?: readonly Resource[];
		hidden?: Permission[];
	} = $props();

	const includes = (list: Permission[], resource: Resource, action: Action) =>
		list.some((p) => p.resource === resource && p.action === action);

	async function toggle(input: HTMLInputElement, permission: Permission) {
		const granted = input.checked;

		if (!(await mutate((granted ? grant : revoke)([permission])))) {
			input.checked = !granted;
		}
	}
</script>

<div class="table-container">
	<table>
		<thead>
			<tr>
				<td></td>
				{#each actionValues as action (action)}
					<th scope="col">{formatLabel(action)}</th>
				{/each}
			</tr>
		</thead>
		<tbody>
			{#each resources as resource (resource)}
				<tr>
					<th scope="row">{formatLabel(resource)}</th>
					{#each actionValues as action (action)}
						<td>
							{#if !includes(hidden, resource, action)}
								<input
									type="checkbox"
									aria-label="{formatEnum(action)} {formatEnum(resource)}"
									checked={includes(permissions, resource, action)}
									onchange={(e) => toggle(e.currentTarget, { resource, action })}
								/>
							{/if}
						</td>
					{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>
