import "../css/app.css";
import { createInertiaApp, router } from "@inertiajs/svelte";

import Root from "./layouts/Root.svelte";

void createInertiaApp({
  layout: () => Root,
  serverHead: true,
  progress: {
    color: "#F53003",
  },
});

if (import.meta.env.DEV && typeof document !== "undefined") {
  document.addEventListener("laravel:restarted", (event) => {
    event.preventDefault();
    router.reload();
  });
}
