<script lang="ts">
    import "./layout.css";
    import favicon from "$lib/assets/favicon.svg";

    let { children } = $props();
</script>

<svelte:head>
    <link rel="icon" href={favicon} />
    <title>Docker Explainer</title>
</svelte:head>
<div class="min-w-screen min-h-scree flex flex-col">
    <header
        class=" flex items-center justify-center border-b-1 border-gray-300"
    >
        <div class="flex flex-col">
            <h1 class="text-5xl font-black my-3">
                <span class="text-blue-500">Dockerfile</span>
                <span class="text-black">Explainer</span>
            </h1>
            <p class="text-slate-400 text-lg">
                GPU-accelerated analysis running on Rust &amp; DigitalOcean.
            </p>
        </div>
    </header>
    <main class="flex-1 flex items-center justify-center">
        {@render children()}
    </main>

    <footer
        class=" footer sm:footer-horizontal footer-center text-base-content p-4 border-t-1 border-gray-300"
    >
        <aside>
            <p>
                Powered by Axum &middot; Rust &middot; Candle &middot;TinyLlama
                1.1B &middot; Sveltekit &middot; Metal
            </p>
        </aside>
    </footer>
</div>
