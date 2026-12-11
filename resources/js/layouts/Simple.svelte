<script lang="ts">
	import type { Snippet } from "svelte";

	let { children }: { children: Snippet } = $props();
</script>

<main class="flex justify-center items-center min-h-screen p-4">
	{@render children()}
</main>
