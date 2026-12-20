import { invoke } from "@tauri-apps/api/core";
import type { Res, Setting } from "@/types";
import { DefaultValue } from "@/types/defaultValue";
import { isTauri } from "@/utils/env";

let cachedSettings: Setting | null = null;

export async function loadSettings(force = false): Promise<Setting> {
	if (cachedSettings && !force) {
		return cachedSettings;
	}
	if (!isTauri()) {
		cachedSettings = DefaultValue.setting();
		return cachedSettings;
	}
	try {
		const res = await invoke<Res<Setting>>("get_settings");
		cachedSettings = res.code === "200" && res.data ? res.data : DefaultValue.setting();
	} catch {
		cachedSettings = DefaultValue.setting();
	}
	return cachedSettings;
}

export async function saveSettings(settings: Setting): Promise<void> {
	if (!isTauri()) {
		cachedSettings = { ...settings };
		return;
	}
	const res = await invoke<Res<boolean>>("save_settings", { settings });
	if (res.code !== "200") {
		throw new Error(res.message || "保存设置失败");
	}
	cachedSettings = { ...settings };
}
