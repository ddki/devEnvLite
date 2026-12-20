<template>
	<Dialog v-model:open="open">
		<DialogTrigger as-child>
			<Button
				:disabled="disabled"
				:title="disabled ? t('common.unsupported-platform') : undefined"
				@click="open = true"
			>
				<HardDriveDownload />
				{{ t("header.backup.text") }}
			</Button>
		</DialogTrigger>
		<DialogContent>
			<DialogHeader>
				<DialogTitle>{{ t("header.backup.text") }}</DialogTitle>
				<DialogDescription>
					{{ t("header.backup.description") }}
				</DialogDescription>
			</DialogHeader>
			<div class="grid gap-4 py-4">
				<div class="grid grid-cols-4 items-center gap-4">
					<Label for="backup-name" class="text-right">
						{{ t("header.backup.name") }}
					</Label>
					<Input
						id="backup-name"
						v-model="name"
						:placeholder="t('header.backup.name')"
						class="col-span-3"
					/>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("header.backup.directory") }}</Label>
					<Input :model-value="backupDir" readonly class="col-span-3" />
				</div>
			</div>
			<DialogFooter>
				<Button :disabled="backingUp" @click="onBackup">
					{{ t("header.backup.text") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { HardDriveDownload } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { computed, ref, watch } from "vue";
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
	DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { usePlatformCapabilities } from "@/composables/usePlatformCapabilities";
import { loadSettings } from "@/lib/settings";
import { errorMessage } from "@/lib/tauri";
import type { Res } from "@/types";

const { t } = useI18n();
const capabilities = usePlatformCapabilities();
const disabled = computed(() => capabilities.value !== null && !capabilities.value.supportsBackup);
const settings = await loadSettings();
const backupDir = ref(settings.envBackupDir);
const defaultName = `${t("header.backup.text")}${t("env.text")}`;
const name = ref(defaultName);
const open = ref(false);
const backingUp = ref(false);

const init = async () => {
	const latest = await loadSettings(true);
	backupDir.value = latest.envBackupDir;
	name.value = defaultName;
};

const onBackup = async () => {
	const title = t("header.backup.text");
	if (!name.value.trim()) {
		toast.warning(title, { description: t("header.backup.error.nameNotEmpty") });
		return;
	}
	backingUp.value = true;
	try {
		const res = await invoke<Res<void>>("backup_os_environment_variables", {
			backupName: name.value.trim(),
		});
		if (res.code === "200") {
			toast.success(title, { description: t("message.success") });
			open.value = false;
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	} finally {
		backingUp.value = false;
	}
};

watch(open, (newValue) => {
	if (newValue) {
		void init();
	}
});
</script>
