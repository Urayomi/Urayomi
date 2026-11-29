<script lang="ts">
	import { Folder } from "@lucide/svelte";
	import { convertFileSrc } from "@tauri-apps/api/core";
	import type { Book } from "$lib/types/LibraryManga";

	interface Props {
		title: string;
		manga: Book[];
		onopen?: () => void;
	}

	let { title, manga, onopen }: Props = $props();

	let covers = $derived(manga.slice(0, 3).map((book) => book.cover_location));
</script>

<button
	type="button"
	onclick={onopen}
	aria-label={`Open ${title} (${manga.length} items)`}
	class="group relative block w-full min-w-0 text-left"
>
	<div
		class="relative aspect-2/3 w-full transition-transform duration-200 group-hover:-translate-y-1"
	>
		<span
			aria-hidden="true"
			class="absolute -top-3 left-3 z-0 h-3 w-16 rounded-t-md border border-b-0 border-primary-text/10 bg-surface transition-colors group-hover:border-accent/40 group-hover:bg-accent/10"
		></span>

		{#each covers as cover, index (cover)}
			<div
				class="absolute inset-0 overflow-hidden rounded-lg border border-primary-text/10 bg-surface shadow-sm"
				style="z-index: {20 - index}; transform: translateY(-{index * 6}px) scale({1 - index * 0.035});"
			>
				<img
					src={convertFileSrc(cover)}
					alt=""
					loading="lazy"
					decoding="async"
					class="size-full object-cover"
				/>
				<div class="absolute inset-0 bg-black/10"></div>
			</div>
		{/each}

		<div
			class="pointer-events-none absolute inset-x-0 bottom-0 z-30 rounded-b-lg bg-gradient-to-t from-black/90 via-black/60 to-transparent p-2.5 pt-10"
		>
			<p class="line-clamp-2 text-xs font-semibold text-white">{title}</p>
			<p class="mt-0.5 flex items-center gap-1 text-[10px] text-white/60">
				<Folder class="size-3" strokeWidth={2} />
				{manga.length} items
			</p>
		</div>
	</div>
</button>
