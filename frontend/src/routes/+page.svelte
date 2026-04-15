<script lang="ts">
    let content = $state(""); // 存储输入框的内容
    let displayedText = $state("");
    let isLoading = $state(false);
    async function handleSubmit() {
        isLoading = true;
        await fetch("http://localhost:8080/api/v1/analyze", {
            method: "POST",
            headers: {
                "Content-Type": "application/json",
            },
            body: JSON.stringify({ dockerfile_content: content }),
        })
            .then((res) => res.json())
            .then((data) => {
                displayedText = data.analysis;
                console.log(displayedText);
            });
        content = "";
        isLoading = false;
    }
</script>

<div class="w-6/10 h-full flex flex-col gap-3 py-3 items-center">
    <textarea
        class="textarea w-full rounded-xl font-sans"
        bind:value={content}
        placeholder="输入Dockerfile内容"
    ></textarea>
    {#if isLoading}
        <span class="loading loading-spinner text-success size-10"></span>
    {:else}
        <button class="btn btn-success w-full" onclick={handleSubmit}
            >提交</button
        >
    {/if}
    <!-- {#if displayedText} -->
    <div
        class="min-h-[calc(100vh-30em)] w-full bg-base-100 p-6 rounded-xl border border-green-300 leading-relaxed font-extrabold font-sans overflow-x-auto"
        style="word-wrap: break-word; overflow-wrap: break-word; white-space: pre-wrap;"
    >
        {displayedText}
    </div>
    <!-- {/if} -->
</div>
