<script lang="ts">
	import { buttonVariants } from "@/components/ui/button";
	import App from "@/layouts/App.svelte";
	import { Link } from "@inertiajs/svelte";

	interface PaginationLink {
		url: string;
		label: string;
		active: boolean;
	}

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
			links: PaginationLink[];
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

		<div class="mt-6">
			<div class="flex justify-center items-center">
				{#each posts.links as link}
					<Link
						href={link.url}
						class={buttonVariants({
							variant: link.active ? "default" : "ghost",
							size: "sm",
						})}
					>
						{@html link.label}
					</Link>
				{/each}
			</div>
		</div>
	{/if}

	<div class="mt-10 text-xs text-center">Laravel Rust v{laravelVersion}</div>
</App>
