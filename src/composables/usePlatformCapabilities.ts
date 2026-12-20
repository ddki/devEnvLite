import { onMounted, readonly, ref } from "vue";
import { getPlatformCapabilities, type PlatformCapabilities } from "@/lib/tauri";

const capabilities = ref<PlatformCapabilities | null>(null);

export function usePlatformCapabilities() {
	onMounted(async () => {
		capabilities.value = await getPlatformCapabilities();
	});
	return readonly(capabilities);
}
