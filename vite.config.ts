import path from "node:path";
import { fileURLToPath } from "node:url";

import VueI18nPlugin from "@intlify/unplugin-vue-i18n/vite";
import tailwindcss from "@tailwindcss/vite";
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";

const rootDir = fileURLToPath(new URL(".", import.meta.url));

// https://vite.dev/config/
export default defineConfig({
	plugins: [
		vue(),
		tailwindcss(),
		VueI18nPlugin({
			include: [path.resolve(rootDir, "./src/locales/*.yml")],
		}),
	],
	resolve: {
		alias: {
			"@": path.resolve(rootDir, "./src"),
		},
	},
	// Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
	clearScreen: false,
	// Tauri expects a fixed port, fail if that port is not available
	server: {
		host: "127.0.0.1",
		port: 5173,
		strictPort: true,
		watch: {
			ignored: ["**/src-tauri/**", "**/target/**"],
		},
	},
	build: {
		target: "esnext",
		rollupOptions: {
			input: {
				index: fileURLToPath(new URL("./index.html", import.meta.url)),
			},
		},
	},
});
