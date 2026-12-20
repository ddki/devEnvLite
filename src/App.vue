<template>
	<Suspense>
		<div class="h-dvh flex flex-col overflow-hidden">
			<div
				v-if="preview"
				class="shrink-0 border-b bg-muted px-3 py-1 text-center text-xs text-muted-foreground"
			>
				{{ t("common.preview-mode") }}
			</div>
			<Header class="shrink-0" />
			<main class="min-h-0 flex-1 border overflow-hidden">
				<ResizablePanelGroup direction="horizontal">
					<ResizablePanel :default-size="30" class="h-full">
						<Config v-model:model-value="currentConfig" />
					</ResizablePanel>
					<ResizableHandle />
					<ResizablePanel :default-size="70" class="h-full">
						<EnvironmentPanel v-if="currentConfig.id" v-model:config="currentConfig" />
						<div v-else class="grid h-full place-items-center text-sm text-muted-foreground">
							{{ t("config.emptyText") }}
						</div>
					</ResizablePanel>
				</ResizablePanelGroup>
			</main>
			<Footer class="shrink-0" />
			<Toaster :expand="true" />
		</div>
		<template #fallback>
			<div class="grid h-dvh place-items-center text-sm text-muted-foreground">
				{{ t("message.loading") }}
			</div>
		</template>
	</Suspense>
</template>

<script setup lang="ts">
import { defineAsyncComponent, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Footer } from "@/components/footer";
import { Header } from "@/components/header";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@/components/ui/resizable";
import { Toaster } from "@/components/ui/sonner";
import { EnvironmentVariableScope } from "@/constants";
import type { EnvConfig } from "@/types";
import { isTauri } from "@/utils/env";
import "vue-sonner/style.css";

const Config = defineAsyncComponent({
	loader: () => import("@/views/config/index.vue"),
	errorComponent: () => import("@/components/common/ComponentError.vue"),
});

const EnvironmentPanel = defineAsyncComponent({
	loader: () => import("@/views/environment/index.vue"),
	errorComponent: () => import("@/components/common/ComponentError.vue"),
});

const { t } = useI18n();
const preview = !isTauri();
const currentConfig = ref<EnvConfig>({
	id: "",
	name: "",
	scope: EnvironmentVariableScope.USER,
	isActive: false,
});
</script>
