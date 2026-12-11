<script lang="ts">
	import { Button } from "@/components/ui/button";
	import { Input } from "@/components/ui/input";
	import App from "@/layouts/App.svelte";
	import { useForm } from "@inertiajs/svelte";

	interface Props {
		laravelVersion: string;
	}

	let { laravelVersion }: Props = $props();

	const form = useForm({
		email: "test@example.com",
		password: "password",
	});

	function submit(event: SubmitEvent) {
		event.preventDefault();

		form.post("/login", {
			onFinish: () => form.reset("password"),
		});
	}
</script>

<App>
	<h4 class="mb-4">Sign In</h4>

	<form onsubmit={submit}>
		<div class="mb-3">
			<Input
				type="email"
				name="email"
				bind:value={form.email}
				autofocus
				autocomplete="email"
				required
			/>
		</div>
		<div class="mb-3">
			<Input type="password" name="password" bind:value={form.password} />
		</div>
		<Button type="submit" class="w-full" disabled={form.processing}>
			{form.processing ? "Signing in..." : "Sign in"}
		</Button>
	</form>

	<div class="mt-10 text-xs text-center">Laravel Rust v{laravelVersion}</div>
</App>
