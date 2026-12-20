import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import type { Res } from "@/types";
import { isTauri } from "@/utils/env";

export interface PlatformCapabilities {
	os: string;
	arch: string;
	supportsEnvRead: boolean;
	supportsEnvWrite: boolean;
	supportsCollate: boolean;
	supportsBackup: boolean;
	supportsRecover: boolean;
	supportsApply: boolean;
	supportsAutoUpdate: boolean;
	note?: string | null;
}

export const previewCapabilities: PlatformCapabilities = {
	os: "preview",
	arch: "browser",
	supportsEnvRead: false,
	supportsEnvWrite: false,
	supportsCollate: false,
	supportsBackup: false,
	supportsRecover: false,
	supportsApply: false,
	supportsAutoUpdate: false,
	note: "浏览器预览模式不支持系统环境变量操作",
};

let capabilitiesPromise: Promise<PlatformCapabilities> | null = null;

export function getPlatformCapabilities(): Promise<PlatformCapabilities> {
	if (!isTauri()) {
		return Promise.resolve(previewCapabilities);
	}
	if (!capabilitiesPromise) {
		capabilitiesPromise = invoke<Res<PlatformCapabilities>>("get_platform_capabilities")
			.then((res) => (res.code === "200" && res.data ? res.data : previewCapabilities))
			.catch(() => ({ ...previewCapabilities, note: "无法读取平台能力" }));
	}
	return capabilitiesPromise;
}

export async function confirmAction(title: string, description: string): Promise<boolean> {
	if (!isTauri()) {
		return window.confirm(`${title}\n\n${description}`);
	}
	try {
		return await ask(description, { title, kind: "warning" });
	} catch {
		return window.confirm(`${title}\n\n${description}`);
	}
}

export function reloadApp(): void {
	window.location.reload();
}

export async function getAppVersion(): Promise<string> {
	if (!isTauri()) {
		return "preview";
	}
	try {
		const { getVersion } = await import("@tauri-apps/api/app");
		return await getVersion();
	} catch {
		return "unknown";
	}
}

export function errorMessage(error: unknown): string {
	if (error instanceof Error) {
		return error.message;
	}
	if (typeof error === "string") {
		return error;
	}
	return "未知错误";
}
