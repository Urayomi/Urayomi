<script lang="ts">
	import { LoaderCircle } from "@lucide/svelte";
	import { fade } from "svelte/transition";

	interface Props {
		show?: boolean;
		label?: string;
	}

	let { show = false, label = "Loading…" }: Props = $props();
</script>

{#if show}
	<div
		role="status"
		aria-live="polite"
		class="fixed inset-0 z-50 flex cursor-progress flex-col items-center justify-center gap-3 bg-background/80 text-primary-text backdrop-blur-sm"
		transition:fade={{ duration: 150 }}
	>
		<LoaderCircle class="size-8 animate-spin text-accent" strokeWidth={2} />
		<p class="text-sm text-primary-text/70">{label}</p>
	</div>
{/if}
