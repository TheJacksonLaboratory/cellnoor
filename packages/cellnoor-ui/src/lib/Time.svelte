<script lang="ts">
	import { formatDate } from './format.ts';

	let { datetime }: { datetime: string } = $props();
</script>

<time {datetime}>{formatDate(datetime)}</time>
