import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export function to_asset_url(ref: string, dir: string): string {
	if (!ref || /^(?:[a-z][a-z0-9+.-]*:|#|\/\/)/i.test(ref)) return ref;
	const base = new URL(
		"file:///" + dir.replace(/\\/g, "/").replace(/^\/+/, ""),
	);
	const path = decodeURIComponent(new URL(ref, base).pathname);
	return convertFileSrc(/^\/[a-z]:/i.test(path) ? path.slice(1) : path);
}

export function prepare_novel(html: string, page_path: string): string {
	const dir = page_path.slice(
		0,
		Math.max(page_path.lastIndexOf("/"), page_path.lastIndexOf("\\")) + 1,
	);
	const body = new DOMParser().parseFromString(html, "text/html").body;

	body.querySelectorAll("script, style, link").forEach((el) => el.remove());
	body.querySelectorAll("a").forEach((a) => a.removeAttribute("href"));

	body.querySelectorAll("img[src]").forEach((img) => {
		img.setAttribute("src", to_asset_url(img.getAttribute("src") ?? "", dir));
	});
	body.querySelectorAll("image").forEach((img) => {
		for (const attr of ["href", "xlink:href"]) {
			const value = img.getAttribute(attr);
			if (value) img.setAttribute(attr, to_asset_url(value, dir));
		}
	});

	return body.innerHTML;
}

export async function load_novel_page(
	path: string | undefined,
): Promise<string> {
	if (!path) return "";
	const html: string = await invoke("get_novel_page", { path });
	return prepare_novel(html, path);
}
