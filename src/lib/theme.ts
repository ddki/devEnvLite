import { isTauri } from "@/utils/env";

let mediaQuery: MediaQueryList | null = null;

export function resolveDark(theme: string, prefersDark: boolean): boolean {
	if (theme === "dark") {
		return true;
	}
	if (theme === "light") {
		return false;
	}
	return prefersDark;
}

export async function applyTheme(theme: string): Promise<void> {
	if (typeof window === "undefined") {
		return;
	}
	const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
	const dark = resolveDark(theme, prefersDark);
	document.documentElement.classList.toggle("dark", dark);
	document.documentElement.classList.toggle("light", !dark);
	if (isTauri()) {
		try {
			const { setTheme } = await import("@tauri-apps/api/app");
			await setTheme(theme === "light" ? "light" : theme === "dark" ? "dark" : null);
		} catch {
			// 原生主题接口不可用时仅保留网页样式切换。
		}
	}
}

export function watchSystemTheme(getTheme: () => string): void {
	if (typeof window === "undefined" || mediaQuery) {
		return;
	}
	mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
	mediaQuery.addEventListener("change", () => {
		const theme = getTheme();
		if (theme !== "light" && theme !== "dark") {
			void applyTheme("auto");
		}
	});
}
