<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { ArrowLeft } from "@lucide/svelte";

	import { mangaStates } from "$lib/components/states/manga_list.svelte";
	import Manga from "$lib/components/common/manga.svelte";
	import Folder from "$lib/components/common/folder.svelte";
	import { parse_manga_name } from "$lib/utils";
	import type { Book } from "$lib/types/LibraryManga";

	mangaStates.manga_list = await invoke("get_manga_list");

	let open = $state<string | null>(null);
	let opened = $state<string | null>(null);

	interface Group {
		key: string;
		title: string;
		manga: Book[];
	}

	type Entry =
		| { kind: "folder"; group: Group }
		| { kind: "manga"; manga: Book };

	function parsed_title(manga: Book) {
		const title =
			manga.metadata?.title?.trim() || parse_manga_name(manga.location);
		return title.replace(/\s+/g, " ").trim() || "Untitled";
	}

	let groups: Group[] = $derived.by(() => {
		const grouped = new Map<string, Group>();

		for (const manga of mangaStates.manga_list) {
			const title = parsed_title(manga);
			const key = title.toLocaleLowerCase();
			const group = grouped.get(key);

			if (group) group.manga.push(manga);
			else grouped.set(key, { key, title, manga: [manga] });
		}

		return [...grouped.values()];
	});

	let entries: Entry[] = $derived.by(() =>
		groups.map((group) =>
			group.manga.length > 1
				? ({ kind: "folder", group } as const)
				: ({ kind: "manga", manga: group.manga[0] } as const),
		),
	);

	let opened_group: Group | null = $derived(
		groups.find((group) => group.key === opened) ?? null,
	);

	function open_folder(key: string) {
		opened = key;
		open = null;
	}

	function close_folder() {
		opened = null;
		open = null;
	}
</script>

<svelte:window
	onclick={(e) => {
		if (!(e.target as Element).closest("[data-card]")) open = null;
	}}
/>

<main
	class="flex min-h-0 min-w-0 flex-1 flex-col overflow-x-hidden overflow-y-auto"
>
	{#if opened_group}
		<header class="mb-4 flex items-center gap-2 pr-5">
			<button
				type="button"
				onclick={close_folder}
				class="flex items-center gap-1.5 rounded px-2 py-1 text-xs text-primary-text/60 transition hover:bg-primary-text/10 hover:text-primary-text"
			>
				<ArrowLeft class="size-4" strokeWidth={2} />
				Library
			</button>

			<span class="text-primary-text/20">/</span>

			<h1 class="min-w-0 truncate text-sm font-semibold text-primary-text/60">
				{opened_group.title}
			</h1>

			<span class="ml-auto shrink-0 text-xs tabular-nums text-primary-text/50">
				{opened_group.manga.length} items
			</span>
		</header>

		<div
			class="grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] gap-4 pr-5"
		>
			{#each opened_group.manga as manga (manga.location)}
				<Manga {manga} bind:open />
			{/each}
		</div>
	{:else if entries.length > 0}
		<div
			class="grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] gap-4 pt-4 pr-5"
		>
			{#each entries as entry (entry.kind === "folder" ? entry.group.key : entry.manga.location)}
				{#if entry.kind === "folder"}
					<Folder
						title={entry.group.title}
						manga={entry.group.manga}
						onopen={() => open_folder(entry.group.key)}
					/>
				{:else}
					<Manga manga={entry.manga} bind:open />
				{/if}
			{/each}
		</div>
	{:else}
		<div class="py-16 text-center">
			<p class="text-sm text-primary-text/50">
				Your library is empty. Use Upload to add manga.
			</p>
		</div>
	{/if}
</main>
