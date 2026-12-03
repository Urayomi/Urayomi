import { setActivity, start } from "tauri-plugin-drpc";
import { Activity, Assets, Timestamps } from "tauri-plugin-drpc/activity";

let rpc_ready: Promise<boolean> | null = null;

export function init_rpc() {
	rpc_ready ??= start("1385376580691427440")
		.then(() => true)
		.catch((e) => {
			console.error("failed to start discord rpc:", e);
			return false;
		});
	return rpc_ready;
}

export async function set_rpc(title: string, state: string) {
	if (!(await rpc_ready)) return;

	try {
		const activity = new Activity()
			.setDetails(title)
			.setState(state)
			.setTimestamps(new Timestamps(Math.floor(Date.now() / 1000)))
			.setAssets(new Assets().setLargeImage("logo"));

		await setActivity(activity);
	} catch (e) {
		console.error("failed to set discord rpc activity:", e);
	}
}
