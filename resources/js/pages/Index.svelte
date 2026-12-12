<script lang="ts">
	import Pagination from "@/components/Pagination.svelte";
	import App from "@/layouts/App.svelte";
	import type { Post } from "@/types";
	import { Link } from "@inertiajs/svelte";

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

		<Pagination links={posts} />
	{/if}

	<div class="mt-10 text-xs text-center">Laravel Rust v{laravelVersion}</div>
</App>
