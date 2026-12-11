<script lang="ts">
	import { Button } from "@/components/ui/button";
	import { Input } from "@/components/ui/input";
	import Simple from "@/layouts/Simple.svelte";
	import { Link, useForm } from "@inertiajs/svelte";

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

<Simple>
	<div class="w-full max-w-sm mx-auto">
		<h4 class="mb-4 text-center">Sign In</h4>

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
				<Input
					type="password"
					name="password"
					bind:value={form.password}
				/>
			</div>
			<Button type="submit" class="w-full" disabled={form.processing}>
				{form.processing ? "Signing in..." : "Sign in"}
			</Button>
		</form>

		<div class="mt-10 text-center">
			<Link href="/" class="text-xs">&larr; Back to Home</Link>
		</div>
	</div>
</Simple>
