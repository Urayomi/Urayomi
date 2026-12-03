import { mangaStates } from "$lib/components/states/manga_list.svelte";
import { MATCH, NAME_MATCH } from "$lib/constants";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export function parse_manga_name(location: string): string {
	const base = location.split(/[\\/]/).pop() ?? location;
	const name = base.match(NAME_MATCH)?.[0] ?? base.replace(/\.[^.]+$/, "");
	return name.replace(/\s+/g, " ").trim();
}

export async function selectFile(novel = false, onStart?: () => void) {
	const paths: string[] | null = await open({
		multiple: true,
		directory: false,
		filters: [
			{
				name: "Image",
				extensions: ["zip", "epub", "cbz"], // removed for now until i confirm if all manga is contained within this
				// extensions: [],
			},
		],
	});

	if (!paths?.length) return;

	onStart?.();

	for (let path of paths) {
		// goes through each selection so uploading is easier.
		let parsed = path?.match(MATCH)?.[0] || "unknown";
		let manga_name = parse_manga_name(path) || "unknown";
		console.log(`manga name is ${manga_name}`);
		await invoke("process_manga", {
			path,
			name: parsed,
			mangaName: manga_name,
			novel,
		});
	}

	window.location.reload();
}

export async function favorite_manga(path: string) {
	await invoke("favorite_manga", { path });
	mangaStates.manga_list = await invoke("get_manga_list");
}

export async function save_progress(path: string, page: number) {
	await invoke("save_progress", { path, page });
}
