export interface UpdateEnvironment {
	isTauri: boolean;
	isDev: boolean;
}

export function shouldAutoCheckUpdates(env: UpdateEnvironment): boolean {
	return env.isTauri && !env.isDev;
}

export function formatBytes(bytes: number): string {
	if (!Number.isFinite(bytes) || bytes <= 0) {
		return "0 B";
	}
	const units = ["B", "KB", "MB", "GB"];
	let value = bytes;
	let unit = 0;
	while (value >= 1024 && unit < units.length - 1) {
		value /= 1024;
		unit += 1;
	}
	return `${value.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`;
}

export function updateProgress(downloaded: number, total: number | null): number {
	if (!total || total <= 0) {
		return 0;
	}
	return Math.min(100, Math.max(0, Math.round((downloaded / total) * 100)));
}
