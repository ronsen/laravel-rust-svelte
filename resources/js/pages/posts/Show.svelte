<script lang="ts">
	import App from "@/layouts/App.svelte";

	interface Post {
		id: number;
		title: string;
		body: string;
		created_at: string;
		updated_at: string;
	}

	interface Props {
		post: Post;
	}

	let { post }: Props = $props();
</script>

<App>
	<h4 class="text-lg font-bold mb-2 pb-2 border-b">{post.title}</h4>

	<div class="prose max-w-none">
		{@html post.body}
	</div>
</App>
