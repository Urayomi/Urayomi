export const MATCH = /[^/\\]+(?=\.[^.]+$|$)/;

export const NAME_MATCH = new RegExp(
	"[^/\\\\]+?(?=\\.[^.]+$|\\(|\\[|\\s-\\s|$)",
);
