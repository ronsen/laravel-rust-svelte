<script lang="ts">
	import { buttonVariants } from "@/components/ui/button";
	import App from "@/layouts/App.svelte";

	interface Props {
		laravelVersion: string;
	}

	let { laravelVersion }: Props = $props();

</script>

<App>
	<div class="mt-10 text-xs text-center">Laravel Rust v{laravelVersion}</div>
</App>
