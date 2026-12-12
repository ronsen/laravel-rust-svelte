<script lang="ts">
	import { Button, buttonVariants } from "@/components/ui/button";
	import { Link } from "@inertiajs/svelte";
	import { ChevronLeft, ChevronRight } from "@lucide/svelte";

	interface Props {
		links: {
			next_page_url: string | null;
			prev_page_url: string | null;
		};
	}

	let { links }: Props = $props();
</script>

<div class="flex justify-between items-center gap-4 mt-6">
	{#if links.prev_page_url}
		<Link
			href={links.prev_page_url}
			class={buttonVariants({ variant: "outline" })}
		>
			<ChevronLeft class="size-4" />
		</Link>
	{:else}
		<Button variant="outline" disabled>
			<ChevronLeft class="size-4" />
		</Button>
	{/if}

	{#if links.next_page_url}
		<Link
			href={links.next_page_url}
			class={buttonVariants({ variant: "outline" })}
		>
			<ChevronRight class="size-4" />
		</Link>
	{:else}
		<Button variant="outline" disabled>
			<ChevronRight class="size-4" />
		</Button>
	{/if}
</div>
