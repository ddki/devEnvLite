import messages from "@intlify/unplugin-vue-i18n/messages";
import { createI18n } from "vue-i18n";
import { loadSettings } from "@/lib/settings";

// 动态初始化 i18n
export async function createI18nInstance() {
	const settings = await loadSettings();
	const locale = settings?.language || "zh-CN";
	return createI18n({
		legacy: false, // Vue 3 推荐使用 composition API
		locale,
		messages,
	});
}
