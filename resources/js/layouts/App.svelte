<script lang="ts">
	import type { Snippet } from "svelte";

	let { children }: { children: Snippet } = $props();
</script>

<main class="w-full md:max-w-lg mx-auto p-10">
	{@render children()}
</main>
