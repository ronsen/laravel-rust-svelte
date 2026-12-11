<script lang="ts">
	import { buttonVariants } from "@/components/ui/button";
	import { Link, router, usePage } from "@inertiajs/svelte";
	import type { Snippet } from "svelte";

	let { children }: { children: Snippet } = $props();

	interface User {
		id: number;
		name: string;
		email: string;
	}

	const page = usePage();
	const appName = $derived(String(page.props.name ?? "Laravel"));
	const user = $derived((page.props.user as User | null) ?? null);

	function logout() {
		router.post("/logout");
	}
</script>

<nav class="bg-background text-foreground flex flex-col">
	<div
		class="bg-background/80 border-border sticky top-0 z-10 border-b backdrop-blur"
	>
		<div
			class="mx-auto flex h-12 w-full max-w-3xl items-center justify-between px-4 sm:px-6"
		>
			<Link href="/" class="font-bold"><span>{appName}</span></Link>
			{#if user}
				<button
					onclick={logout}
					class={buttonVariants({ variant: "ghost" })}
				>
					Sign Out
				</button>
			{:else}
				<Link
					href="/login"
					class={buttonVariants({ variant: "ghost" })}
				>
					Sign In
				</Link>
			{/if}
		</div>
	</div>
</nav>

<main class="w-full md:max-w-3xl mx-auto px-4 sm:px-6 py-6">
	{@render children()}
</main>
