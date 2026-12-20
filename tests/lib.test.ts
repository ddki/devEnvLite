import { describe, expect, it } from "vitest";
import { getPlatformCapabilities, previewCapabilities } from "@/lib/tauri";
import { resolveDark } from "@/lib/theme";
import { formatBytes, shouldAutoCheckUpdates, updateProgress } from "@/lib/update";
import { DefaultValue } from "@/types/defaultValue";
import { validateUrl } from "@/utils/ValidateUtil";

describe("validateUrl", () => {
	it("accepts http and https urls including ip and localhost", () => {
		expect(validateUrl("https://example.com/config.json")).toBe(true);
		expect(validateUrl("http://127.0.0.1:8080/config.json")).toBe(true);
		expect(validateUrl("http://localhost:5173/a.json")).toBe(true);
	});

	it("rejects empty, relative and non-http schemes", () => {
		expect(validateUrl("")).toBe(false);
		expect(validateUrl("/config.json")).toBe(false);
		expect(validateUrl("ftp://example.com/a.json")).toBe(false);
		expect(validateUrl("not a url")).toBe(false);
	});
});

describe("default values", () => {
	it("provides independent defaults for configs and variables", () => {
		const first = DefaultValue.envConfig();
		const second = DefaultValue.envConfig();
		expect(first).not.toBe(second);
		expect(first.scope).toBe("user");
		expect(first.isActive).toBe(false);
		expect(DefaultValue.setting().language).toBe("zh-CN");
		expect(DefaultValue.environmentVariable().key).toBe("");
	});
});

describe("update helpers", () => {
	it("auto checks only in tauri production builds", () => {
		expect(shouldAutoCheckUpdates({ isTauri: true, isDev: false })).toBe(true);
		expect(shouldAutoCheckUpdates({ isTauri: true, isDev: true })).toBe(false);
		expect(shouldAutoCheckUpdates({ isTauri: false, isDev: false })).toBe(false);
	});

	it("formats download sizes and progress", () => {
		expect(formatBytes(0)).toBe("0 B");
		expect(formatBytes(512)).toBe("512 B");
		expect(formatBytes(1536)).toBe("1.5 KB");
		expect(formatBytes(10 * 1024 * 1024)).toBe("10.0 MB");
		expect(updateProgress(5, 10)).toBe(50);
		expect(updateProgress(5, 0)).toBe(0);
		expect(updateProgress(20, 10)).toBe(100);
	});
});

describe("theme and preview capabilities", () => {
	it("resolves system preference only for auto theme", () => {
		expect(resolveDark("dark", false)).toBe(true);
		expect(resolveDark("light", true)).toBe(false);
		expect(resolveDark("auto", true)).toBe(true);
		expect(resolveDark("auto", false)).toBe(false);
	});

	it("returns preview capabilities outside tauri", async () => {
		const caps = await getPlatformCapabilities();
		expect(caps).toEqual(previewCapabilities);
		expect(caps.supportsApply).toBe(false);
	});
});
