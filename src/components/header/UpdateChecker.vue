<template>
	<Button
		variant="ghost"
		size="icon"
		:title="t('update.check')"
		:disabled="checking"
		@click="checkForUpdate(true)"
	>
		<RefreshCw class="h-4 w-4" :class="{ 'animate-spin': checking }" />
	</Button>
	<Dialog v-model:open="dialogOpen">
		<DialogContent>
			<DialogHeader>
				<DialogTitle>{{ t("update.available") }}</DialogTitle>
				<DialogDescription>
					{{ update?.currentVersion }} → {{ update?.version }}
				</DialogDescription>
			</DialogHeader>
			<div class="grid gap-3 py-2 text-sm">
				<p v-if="update?.date" class="text-xs text-muted-foreground">
					{{ update.date }}
				</p>
				<ScrollArea v-if="update?.body" class="max-h-52 rounded border p-2">
					<pre class="whitespace-pre-wrap font-sans text-xs leading-5">{{ update.body }}</pre>
				</ScrollArea>
				<div v-if="installing" class="grid gap-1">
					<div class="flex justify-between text-xs text-muted-foreground">
						<span>{{ progressLabel }}</span>
						<span>{{ progress }}%</span>
					</div>
					<div class="h-2 w-full overflow-hidden rounded bg-secondary">
						<div class="h-full bg-primary transition-all" :style="{ width: `${progress}%` }" />
					</div>
				</div>
				<p v-if="error" class="text-sm text-destructive">{{ error }}</p>
			</div>
			<DialogFooter class="flex-wrap gap-2">
				<Button variant="ghost" @click="openReleasePage">
					{{ t("update.open-release") }}
				</Button>
				<Button variant="secondary" :disabled="installing" @click="dialogOpen = false">
					{{ t("update.later") }}
				</Button>
				<Button :disabled="installing" @click="installUpdate">
					{{ t("update.install") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { RefreshCw } from "@lucide/vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Button } from "@/components/ui/button";
import {
	Dialog,
	DialogContent,
	DialogDescription,
	DialogFooter,
	DialogHeader,
	DialogTitle,
} from "@/components/ui/dialog";
import { ScrollArea } from "@/components/ui/scroll-area";
import { errorMessage, getPlatformCapabilities } from "@/lib/tauri";
import { formatBytes, shouldAutoCheckUpdates, updateProgress } from "@/lib/update";
import { isTauri } from "@/utils/env";

const RELEASE_URL = "https://github.com/ddki/devEnvLite/releases/latest";
const { t } = useI18n();

const checking = ref(false);
const installing = ref(false);
const dialogOpen = ref(false);
const update = ref<Update | null>(null);
const progress = ref(0);
const downloaded = ref(0);
const total = ref<number | null>(null);
const error = ref<string | null>(null);

const progressLabel = computed(() => {
	if (progress.value >= 100) {
		return t("update.installing");
	}
	const totalText = total.value ? ` / ${formatBytes(total.value)}` : "";
	return `${t("update.downloading")} ${formatBytes(downloaded.value)}${totalText}`;
});

const checkForUpdate = async (manual: boolean) => {
	if (!isTauri()) {
		if (manual) {
			toast.info(t("update.failed"), { description: t("common.preview-mode") });
		}
		return;
	}
	if (checking.value) {
		return;
	}
	checking.value = true;
	error.value = null;
	try {
		const result = await check();
		if (result) {
			update.value = result;
			dialogOpen.value = true;
		} else if (manual) {
			toast.success(t("update.up-to-date"));
		}
	} catch {
		if (manual) {
			toast.error(t("update.failed"), { description: t("footer.connect-failed") });
		}
	} finally {
		checking.value = false;
	}
};

const installUpdate = async () => {
	if (!update.value || installing.value) {
		return;
	}
	installing.value = true;
	error.value = null;
	progress.value = 0;
	downloaded.value = 0;
	total.value = null;
	try {
		await update.value.downloadAndInstall((event) => {
			if (event.event === "Started") {
				total.value = event.data.contentLength ?? null;
			} else if (event.event === "Progress") {
				downloaded.value += event.data.chunkLength;
				progress.value = updateProgress(downloaded.value, total.value);
			} else if (event.event === "Finished") {
				progress.value = 100;
			}
		});
		toast.success(t("update.restarting"));
		await relaunch();
	} catch (e) {
		const baseMessage = errorMessage(e);
		const capabilities = await getPlatformCapabilities();
		error.value =
			capabilities.os === "macos"
				? `${baseMessage}\n${t("update.macos-install-hint")}`
				: baseMessage;
		toast.error(t("update.failed"), { description: error.value });
	} finally {
		installing.value = false;
	}
};

const openReleasePage = async () => {
	if (isTauri()) {
		await openUrl(RELEASE_URL);
	} else {
		window.open(RELEASE_URL, "_blank", "noopener");
	}
};

onMounted(() => {
	if (shouldAutoCheckUpdates({ isTauri: isTauri(), isDev: import.meta.env.DEV })) {
		void checkForUpdate(false);
	}
});
</script>
