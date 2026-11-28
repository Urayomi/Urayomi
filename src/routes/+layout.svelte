<script lang="ts">
	import { sidebarState } from "$lib/components/states/sidebar.svelte";
	import Sidebar from "../lib/components/sidebar.svelte";
	import Titlebar from "../lib/components/titlebar.svelte";
	import "./layout.css";
	const { children } = $props();

	import { init_rpc, set_rpc } from "$lib/constants/util";

	document.addEventListener("contextmenu", (event) => event.preventDefault());

	await init_rpc();
	set_rpc("Reading Manga...", "Home page");
</script>

<main class="flex h-dvh w-full">
	{#if !sidebarState.hidden}
		<Sidebar />
	{/if}
	<div class="flex flex-1 min-h-0 min-w-0 bg-surface flex-col">
		<Titlebar />

		<div
			class="bg-background min-h-0 min-w-0 flex flex-1 rounded-tl-2xl p-2 overflow-hidden"
		>
			{@render children()}
		</div>
	</div>
</main>
