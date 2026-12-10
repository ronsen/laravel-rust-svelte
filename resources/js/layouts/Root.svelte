<script lang="ts">
    import { ModeWatcher } from "mode-watcher";
    import type { Snippet } from "svelte";

    let { children }: { children: Snippet } = $props();
</script>

<ModeWatcher defaultMode="system" />

{@render children?.()}
