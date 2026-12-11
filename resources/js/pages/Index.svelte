<script lang="ts">
	import { Button, buttonVariants } from "@/components/ui/button";
	import App from "@/layouts/App.svelte";
	import { Link } from "@inertiajs/svelte";
	import { ChevronLeft, ChevronRight } from "@lucide/svelte";

	interface Post {
		id: number;
		title: string;
		body: string;
		created_at: string;
		updated_at: string;
	}

	interface Props {
		posts: {
			data: Post[];
			next_page_url: string | null;
			prev_page_url: string | null;
		};
		laravelVersion: string;
	}

	let { posts, laravelVersion }: Props = $props();
</script>

<App>
	{#if posts.data.length !== 0}
		{#each posts.data as post}
			<div class="mb-3 border-b pb-3">
				<h5><Link href="/posts/{post.id}">{post.title}</Link></h5>
			</div>
		{/each}

		<div class="flex justify-between items-center gap-4 mt-6">
			{#if posts.prev_page_url}
				<Link
					href={posts.prev_page_url}
					class={buttonVariants({ variant: "outline" })}
				>
					<ChevronLeft class="size-4" />
				</Link>
			{:else}
				<Button variant="outline" disabled>
					<ChevronLeft class="size-4" />
				</Button>
			{/if}

			{#if posts.next_page_url}
				<Link
					href={posts.next_page_url}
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
	{/if}

	<div class="mt-10 text-xs text-center">Laravel Rust v{laravelVersion}</div>
</App>
