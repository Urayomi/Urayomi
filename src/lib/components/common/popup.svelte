<script module lang="ts">
	export interface PopupOption {
		/** Text shown next to the checkbox. */
		label: string;
		/** Optional secondary text. */
		description?: string;
		/** Stable key used in the result. Falls back to the label. */
		value?: string;
		/** Initial checked state. */
		checked?: boolean;
	}

	export interface PopupButton {
		label: string;
		variant?: "primary" | "ghost" | "danger";
		/** Set to false to keep the popup open after the click. */
		close?: boolean;
		onClick?: (result: PopupResult) => void;
	}

	export interface PopupResult {
		/** Clicked button label, or "cancel" for the X / backdrop / Escape. */
		action: string;
		/** Current checkbox values keyed by option value (or label). */
		checked: Record<string, boolean>;
	}
</script>

<script lang="ts">
	import { tick } from "svelte";
	import { cubicOut } from "svelte/easing";
	import { fade, scale } from "svelte/transition";
	import { Check, X } from "@lucide/svelte";

	interface Props {
		open?: boolean;
		header?: string;
		description?: string;
		options?: PopupOption[];
		buttons?: PopupButton[];
		/** Runs after any button click, cancel, backdrop click or Escape. */
		onResult?: (result: PopupResult) => void;
	}

	let {
		open = $bindable(false),
		header = "Popup",
		description = "",
		options = [],
		buttons = [],
		onResult,
	}: Props = $props();

	let checked = $state<boolean[]>([]);
	let dialog = $state<HTMLDivElement>();
	const titleId = $props.id();

	$effect(() => {
		if (open) {
			checked = options.map((option) => option.checked ?? false);
			tick().then(() => dialog?.focus());
		}
	});

	function snapshot(): Record<string, boolean> {
		return Object.fromEntries(
			options.map((option, index) => [
				option.value ?? option.label,
				checked[index] ?? false,
			]),
		);
	}

	function finish(action: string) {
		const result: PopupResult = { action, checked: snapshot() };
		onResult?.(result);
		open = false;
	}

	function press(button: PopupButton) {
		const result: PopupResult = { action: button.label, checked: snapshot() };
		button.onClick?.(result);
		onResult?.(result);
		if (button.close !== false) open = false;
	}

	function handleKeydown(event: KeyboardEvent) {
		if (open && event.key === "Escape") {
			event.preventDefault();
			finish("cancel");
		}
	}

	function variantClass(variant: PopupButton["variant"]) {
		switch (variant) {
			case "primary":
				return "bg-accent text-white hover:bg-accent/90";
			case "danger":
				return "bg-red-500/90 text-white hover:bg-red-500";
			default:
				return "bg-primary-text/10 text-primary-text hover:bg-primary-text/20";
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
	<div class="fixed inset-0 z-50 flex items-center justify-center p-4">
		<button
			type="button"
			tabindex="-1"
			aria-label="Close popup"
			class="absolute inset-0 cursor-default bg-black/50 backdrop-blur-[2px]"
			onclick={() => finish("cancel")}
			transition:fade={{ duration: 150 }}
		></button>

		<div
			bind:this={dialog}
			role="dialog"
			aria-modal="true"
			aria-labelledby={titleId}
			tabindex="-1"
			class="relative w-full max-w-sm rounded-xl border border-primary-text/10 bg-surface p-5 text-primary-text shadow-2xl outline-none"
			in:scale={{ duration: 180, start: 0.96, easing: cubicOut }}
			out:scale={{ duration: 120, start: 0.96, easing: cubicOut }}
		>
			<div class="flex items-start justify-between gap-4">
				<div class="min-w-0">
					<h2 id={titleId} class="text-base font-semibold">{header}</h2>
					{#if description}
						<p class="mt-1 text-xs text-primary-text/50">{description}</p>
					{/if}
				</div>

				<button
					type="button"
					aria-label="Close"
					onclick={() => finish("cancel")}
					class="-mr-1 -mt-1 flex size-7 shrink-0 items-center justify-center rounded-md text-primary-text/50 transition-colors hover:bg-primary-text/10 hover:text-primary-text"
				>
					<X class="size-4" strokeWidth={2} />
				</button>
			</div>

			{#if options.length > 0}
				<div class="mt-4 flex flex-col gap-2">
					{#each options as option, index (option.value ?? index)}
						<label
							class="flex cursor-pointer items-start gap-3 rounded-lg border border-primary-text/10 p-3 transition-colors hover:bg-primary-text/5"
						>
							<input
								type="checkbox"
								bind:checked={checked[index]}
								class="peer sr-only"
							/>

							<span
								aria-hidden="true"
								class="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded border border-primary-text/30 transition-colors peer-checked:border-accent peer-checked:bg-accent peer-focus-visible:ring-2 peer-focus-visible:ring-accent/50"
							>
								{#if checked[index]}
									<Check class="size-3 text-white" strokeWidth={3} />
								{/if}
							</span>

							<span class="min-w-0">
								<span class="block text-sm">{option.label}</span>
								{#if option.description}
									<span class="block text-xs text-primary-text/40">
										{option.description}
									</span>
								{/if}
							</span>
						</label>
					{/each}
				</div>
			{/if}

			{#if buttons.length > 0}
				<div class="mt-5 flex justify-end gap-2">
					{#each buttons as button (button.label)}
						<button
							type="button"
							onclick={() => press(button)}
							class="rounded-lg px-3.5 py-2 text-xs font-medium transition-colors {variantClass(
								button.variant,
							)}"
						>
							{button.label}
						</button>
					{/each}
				</div>
			{/if}
		</div>
	</div>
{/if}
