<template>
	<Dialog v-model:open="open">
		<DialogTrigger as-child>
			<Button variant="ghost" size="icon" :title="t('header.setting')">
				<Settings />
			</Button>
		</DialogTrigger>
		<DialogContent class="max-h-[90dvh] overflow-y-auto">
			<DialogHeader>
				<DialogTitle>{{ t("header.setting") }}</DialogTitle>
				<DialogDescription />
			</DialogHeader>
			<div class="grid gap-4 py-4">
				<div class="grid grid-cols-4 items-center gap-4">
					<Label for="theme" class="text-right">
						{{ t("settings.theme.text") }}
					</Label>
					<Select v-model="settingData.theme">
						<SelectTrigger class="col-span-3">
							<SelectValue :placeholder="t('settings.theme.text')" />
						</SelectTrigger>
						<SelectContent>
							<SelectGroup>
								<SelectItem v-for="item in themeList" :key="item.value" :value="item.value">
									{{ item.label }}
								</SelectItem>
							</SelectGroup>
						</SelectContent>
					</Select>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label for="language" class="text-right">
						{{ t("settings.language") }}
					</Label>
					<Select v-model="settingData.language">
						<SelectTrigger class="col-span-3">
							<SelectValue :placeholder="t('settings.language')" />
						</SelectTrigger>
						<SelectContent>
							<SelectGroup>
								<SelectItem v-for="item in languageList" :key="item.value" :value="item.value">
									{{ item.label }}
								</SelectItem>
							</SelectGroup>
						</SelectContent>
					</Select>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("settings.home-dir") }}</Label>
					<LocalFileInput
						v-model="settingData.homeDir"
						type="folder"
						:placeholder="t('settings.home-dir')"
						class="col-span-3"
					/>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("settings.cache-dir") }}</Label>
					<LocalFileInput
						v-model="settingData.cacheDir"
						type="folder"
						:placeholder="t('settings.cache-dir')"
						class="col-span-3"
					/>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("settings.data-dir") }}</Label>
					<LocalFileInput
						v-model="settingData.dataDir"
						type="folder"
						:placeholder="t('settings.data-dir')"
						class="col-span-3"
					/>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("settings.env-backup-dir") }}</Label>
					<LocalFileInput
						v-model="settingData.envBackupDir"
						type="folder"
						:placeholder="t('settings.env-backup-dir')"
						class="col-span-3"
					/>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("settings.log-dir") }}</Label>
					<LocalFileInput
						v-model="settingData.logDir"
						type="folder"
						:placeholder="t('settings.log-dir')"
						:disabled="true"
						class="col-span-3"
					/>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("version") }}</Label>
					<Badge>{{ appVersion }}</Badge>
				</div>
			</div>
			<DialogFooter>
				<Button type="submit" :disabled="saving" @click="onSave">
					{{ t("operate.save") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { Settings } from "@lucide/vue";
import { computed, reactive, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { LocalFileInput } from "@/components/common/index";
import { Badge } from "@/components/ui/badge";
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
import { Label } from "@/components/ui/label";
import {
	Select,
	SelectContent,
	SelectGroup,
	SelectItem,
	SelectTrigger,
	SelectValue,
} from "@/components/ui/select";
import { getThemeList, languageList } from "@/constants";
import { loadSettings, saveSettings } from "@/lib/settings";
import { errorMessage, getAppVersion } from "@/lib/tauri";
import { applyTheme } from "@/lib/theme";
import type { Setting } from "@/types";

const appVersion = await getAppVersion();
const { t, locale } = useI18n();
const themeList = computed(() => getThemeList(t));
const setting = await loadSettings();
const settingData = reactive<Setting>({ ...setting });
const open = ref(false);
const saving = ref(false);

const onSave = async () => {
	const title = t("header.setting");
	for (const key of ["homeDir", "cacheDir", "dataDir", "envBackupDir"] as const) {
		if (!settingData[key]?.trim()) {
			toast.warning(title, { description: t("settings.error.directoryNotEmpty") });
			return;
		}
	}
	saving.value = true;
	try {
		await saveSettings({ ...settingData });
		await applyTheme(settingData.theme);
		locale.value = settingData.language;
		open.value = false;
		const message =
			setting.dataDir !== settingData.dataDir
				? t("settings.restart-required")
				: t("message.success");
		toast.success(title, { description: message });
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	} finally {
		saving.value = false;
	}
};

watch(open, async (newValue) => {
	if (newValue) {
		const latest = await loadSettings(true);
		Object.assign(settingData, latest);
	}
});
</script>
