<template>
	<div class="h-full w-full grid grid-rows-[3.5rem_1fr]">
		<div class="flex flex-row flex-2 justify-start items-center gap-2 border-b px-2">
			<ImportDialog @reload="loadSettings" />
			<EditPopover operate="new" @reload="loadSettings">
				<Button variant="outline">
					<FilePlus />
					{{ `${t("operate.new")}${t("config.text")}` }}
				</Button>
			</EditPopover>
			<ApplyConfig />
		</div>
		<ScrollArea class="h-full w-full p-2 overflow-hidden sm:mt-1 md:mt-2">
			<p class="text-secondary-foreground text-center" v-if="configs.length < 1">
				{{ t("config.emptyText") }}
			</p>
			<div
				:class="`grid grid-flow-col grid-cols-1 justify-between items-center hover:bg-secondary rounded-md ${item.currentSelectedClass}`"
				v-for="item in configs"
				:key="item.id"
			>
				<div class="flex flex-row gap-2 h-full items-center p-2" @click="selectedConfig(configs, item)">
					<CircleCheckBig class="text-destructive" v-if="item.isActive" />
					<File v-else />
					<div class="grid grid-flow-row w-full justify-start items-center">
						<span class="truncate">{{ item.name }}</span>
						<span class="text-ellipsis text-nowrap overflow-hidden text-muted-foreground text-xs">
							{{ item.description }}
						</span>
					</div>
				</div>
				<div class="grid grid-flow-col">
					<EditPopover operate="edit" :id="item.id" @reload="loadSettings">
						<Button variant="ghost" size="icon">
							<Pencil class="h-4 w-4" />
						</Button>
					</EditPopover>
					<DropdownMenu>
						<DropdownMenuTrigger as-child>
							<Button variant="ghost" size="icon">
								<Ellipsis class="h-4 w-4" />
							</Button>
						</DropdownMenuTrigger>
						<DropdownMenuContent>
							<DropdownMenuItem @click="switchActive(item)">
								<Switch :model-value="item.isActive" />
								<span v-if="item.isActive">{{ t("operate.status.actived") }}</span>
								<span v-else>{{ t("operate.status.inactive") }}</span>
							</DropdownMenuItem>
							<DropdownMenuItem @click="dropdownMenuExport(item)">
								<FileDown class="mr-2 h-4 w-4" />
								<span>{{ t("operate.export") }}</span>
							</DropdownMenuItem>
							<DropdownMenuItem @click="dropdownMenuDelete(item)">
								<Trash2 class="mr-2 h-4 w-4 text-destructive" />
								<span class="text-destructive">{{ t("operate.delete") }}</span>
							</DropdownMenuItem>
						</DropdownMenuContent>
					</DropdownMenu>
				</div>
			</div>
		</ScrollArea>
	</div>
</template>

<script setup lang="ts">
import { CircleCheckBig, Ellipsis, File, FileDown, FilePlus, Pencil, Trash2 } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { onMounted, provide, type Ref, ref } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { ApplyConfig, EditPopover, ImportDialog } from "@/components/config";
import { Button } from "@/components/ui/button";
import {
	DropdownMenu,
	DropdownMenuContent,
	DropdownMenuItem,
	DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Switch } from "@/components/ui/switch";
import { confirmAction, errorMessage } from "@/lib/tauri";
import type { EnvConfig, Res } from "@/types";
import { DefaultValue } from "@/types/defaultValue";

interface ConfigData extends EnvConfig {
	currentSelectedClass?: string;
}

const model = defineModel<EnvConfig>();
const { t } = useI18n();
const configs = ref<ConfigData[]>([]);

const listEnvConfigs = async (): Promise<EnvConfig[]> => {
	const res = await invoke<Res<EnvConfig[]>>("list_env_configs");
	if (res.code !== "200" || !res.data) {
		throw new Error(res.message || t("message.error"));
	}
	return res.data;
};

const loadSettings = async () => {
	try {
		const res = await listEnvConfigs();
		configs.value = res.map((item) => ({ ...item }));
		if (configs.value.length === 0) {
			model.value = { ...DefaultValue.envConfig(), id: "" };
			return;
		}
		const selectedId = model.value?.id;
		const target = configs.value.find((item) => item.id === selectedId) || configs.value[0];
		selectedConfig(configs.value, target);
	} catch (err) {
		toast.error(`${t("operate.query")}${t("config.text")}`, {
			description: errorMessage(err),
		});
	}
};

onMounted(() => {
	void loadSettings();
});

const selectedConfig = (list: ConfigData[], config: ConfigData) => {
	for (const item of list) {
		item.currentSelectedClass = item.id === config.id ? "bg-secondary" : "";
	}
	model.value = { ...config };
};

const switchActive = async (config: ConfigData) => {
	const title = t("operate.active");
	try {
		const res = await invoke<Res<void>>("update_env_config", {
			config: { ...config, isActive: !config.isActive },
		});
		if (res.code === "200") {
			await loadSettings();
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	}
};

const dropdownMenuDelete = async (config: ConfigData) => {
	const title = `${t("operate.delete")}${t("config.text")}`;
	const confirmed = await confirmAction(title, t("common.confirm-delete"));
	if (!confirmed) {
		return;
	}
	try {
		const res = await invoke<Res<void>>("delete_env_config_transaction", { id: config.id });
		if (res.code === "200") {
			await loadSettings();
			toast.success(title, { description: t("message.success") });
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	}
};

const dropdownMenuExport = async (config: ConfigData) => {
	const title = `${t("operate.export")}${t("config.text")}`;
	try {
		const res = await invoke<Res<void>>("export_env_config", { id: config.id });
		if (res.code === "200") {
			toast.success(title, { description: t("message.success") });
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	}
};

const checkConfigNameHasExists = async (
	configName: string,
	excludeConfigId: string | undefined,
	title: string,
): Promise<boolean> => {
	try {
		const res = await invoke<Res<boolean>>("check_config_name_exists", {
			configName,
			excludeConfigId,
		});
		if (res.code === "200") {
			if (res.data) {
				toast.warning(title, { description: t("config.error.nameExists") });
				return true;
			}
			return false;
		}
		toast.error(title, { description: res.message || t("message.error") });
		return true;
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
		return true;
	}
};

provide<Ref<EnvConfig[]>>("envConfigs", configs);
provide("loadSettings", loadSettings);
provide("checkConfigNameHasExists", checkConfigNameHasExists);
</script>
