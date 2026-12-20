<template>
	<footer class="grid grid-flow-col gap-4 justify-center items-center text-sm">
		<AppVersion />
		<button
			type="button"
			class="inline-flex items-center gap-1 hover:text-primary"
			@click="openLicense"
		>
			<Copyright class="h-4 w-4" />
			<span>GPL-3.0</span>
		</button>
	</footer>
</template>

<script setup lang="ts">
import { Copyright } from "@lucide/vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { defineAsyncComponent } from "vue";
import { isTauri } from "@/utils/env";

const AppVersion = defineAsyncComponent(() => import("./AppVersion.vue"));
const LICENSE_URL = "https://www.gnu.org/licenses/gpl-3.0.html";

const openLicense = async () => {
	if (isTauri()) {
		await openUrl(LICENSE_URL);
	} else {
		window.open(LICENSE_URL, "_blank", "noopener");
	}
};
</script>
