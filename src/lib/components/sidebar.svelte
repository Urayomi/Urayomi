<script lang="ts">
	import { goto } from "$app/navigation";
	import {
		Bookmark,
		Clock,
		EyeOff,
		Library,
		Plus,
		Search,
		Settings,
	} from "@lucide/svelte";
	import { page } from "$app/state";

	import Seperator from "./common/seperator.svelte";
	import FillSpace from "./common/fill_space.svelte";
	import CenterHorizontal from "./common/center_horizontal.svelte";
	import { sidebarState } from "./states/sidebar.svelte";
	import Button from "./common/button.svelte";
	import Popup from "./common/popup.svelte";
	import LoadingScreen from "./common/loading_screen.svelte";
	import { selectFile } from "$lib/constants/util";

	let uploadOpen = $state(false);
	let uploading = $state(false);

	const isActive = (path: string) =>
		page.url.pathname === path ? "bg-primary-text/10" : "";
</script>

<div
	class="
		h-full bg-surface flex flex-col pt-2
		text-primary-text/90 gap-3 font-sans
		overflow-hidden
		transition-[width] duration-200
		{sidebarState.expanded ? 'w-48' : 'w-12'}
	"
>
	<div class="pl-3">
		<button
			title="menu"
			onclick={() => (sidebarState.expanded = !sidebarState.expanded)}
		>
			<svg
				fill="none"
				viewBox="0 0 24 24"
				stroke-width="1.5"
				stroke="currentColor"
				class="size-6 cursor-pointer"
			>
				<path
					stroke-linecap="round"
					stroke-linejoin="round"
					d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5"
				/>
			</svg>
		</button>
	</div>

	<CenterHorizontal><Seperator /></CenterHorizontal>

	<div class="flex flex-col gap-3 pl-2">
		<Button
			Text={Library}
			label="library"
			onclick={() => goto("/")}
			class="p-1 {isActive('/')}"
		/>

		<Button
			Text={Bookmark}
			label="bookmarks"
			onclick={() => goto("/bookmarks")}
			class="p-1 {isActive('/bookmarks')}"
		/>

		<Button
			Text={Clock}
			label="history"
			onclick={() => goto("/history")}
			class="p-1 {isActive('/history')}"
		/>

		<Button
			Text={Search}
			label="search"
			onclick={() => goto("/search")}
			class="p-1 {isActive('/search')}"
		/>
	</div>

	<FillSpace />

	<CenterHorizontal><Seperator /></CenterHorizontal>

	<div class="flex gap-2 flex-col">
		<div class="flex flex-col pl-2">
			<Button
				Text={Plus}
				label="upload"
				onclick={() => (uploadOpen = true)}
				class="p-1 {isActive('settings')}"
			/>
		</div>

		<div class="flex flex-col gap-5 mb-2 pl-2">
			<Button
				Text={Settings}
				label="settings"
				onclick={() => goto("/settings")}
				class="p-1 {isActive('settings')}"
			/>
		</div>
	</div>

	<Popup
		bind:open={uploadOpen}
		header="Upload manga"
		description="Select one or more archives to add to your library."
		options={[
			{
				label: "This is a novel",
				value: "novel",
				description: "Import the archive as text instead of images.",
			},
		]}
		buttons={[
			{ label: "Cancel" },
			{ label: "Select files", variant: "primary" },
		]}
		onResult={(result) => {
			if (result.action !== "Select files") return;

			selectFile(result.checked.novel, () => (uploading = true)).finally(
				() => (uploading = false),
			);
		}}
	/>

	<LoadingScreen show={uploading} label="Importing manga…" />
</div>
