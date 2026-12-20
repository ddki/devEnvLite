import { createApp } from "vue";

import App from "./App.vue";
import { loadSettings } from "./lib/settings";
import { applyTheme, watchSystemTheme } from "./lib/theme";
import { createI18nInstance } from "./locales";
import "./styles/index.css";
import { disableContextMenu, disableRefresh } from "./utils/Webview";

const settings = await loadSettings();
await applyTheme(settings.theme);
watchSystemTheme(() => settings.theme);

const app = createApp(App);
app.use(await createI18nInstance());
app.mount("#main");

const setup = async () => {
	const isProduction = import.meta.env.PROD;
	// 禁止刷新
	disableRefresh(isProduction);
	// 禁止右键菜单
	disableContextMenu(isProduction);
};

await setup();
