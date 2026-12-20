<template>
	<Dialog v-model:open="dialogOpen">
		<DialogTrigger as-child>
			<Button variant="outline" @click="dialogOpen = true">
				<Import />
				{{ t("config.import-config.text") }}
			</Button>
		</DialogTrigger>
		<DialogContent class="max-h-[90dvh] overflow-y-auto">
			<DialogHeader>
				<DialogTitle>{{ t("config.import-config.text") }}</DialogTitle>
				<DialogDescription>
					{{ t("config.import-config.description") }}
				</DialogDescription>
			</DialogHeader>
			<Tabs default-value="system">
				<TabsList class="grid w-full grid-cols-3">
					<TabsTrigger value="system">
						{{ t("config.import-config.types.env.text") }}
					</TabsTrigger>
					<TabsTrigger value="file">
						{{ t("config.import-config.types.file.text") }}
					</TabsTrigger>
					<TabsTrigger value="url">
						{{ t("config.import-config.types.url.text") }}
					</TabsTrigger>
				</TabsList>
				<TabsContent value="system">
					<Card>
						<CardHeader class="items-center">
							<CardTitle>{{ t("config.import-config.types.env.text") }}</CardTitle>
							<CardDescription>
								{{ t("config.import-config.types.env.description") }}
							</CardDescription>
						</CardHeader>
						<CardContent class="space-y-2">
							<p v-if="envImportDisabled" class="text-xs text-muted-foreground">
								{{ capabilities?.note || t("common.unsupported-platform") }}
							</p>
							<div class="grid grid-cols-4 items-center gap-2">
								<Label class="text-right">{{ t("config.import-config.types.env.scope") }}</Label>
								<RadioGroup v-model="systemScope" class="col-span-3">
									<div
										v-for="item in scopesList"
										:key="item.value"
										class="flex items-center space-x-2"
									>
										<RadioGroupItem :id="`import-scope-${item.value}`" :value="item.value" />
										<Label :for="`import-scope-${item.value}`">{{ item.label }}</Label>
									</div>
								</RadioGroup>
							</div>
							<div class="grid grid-cols-4 items-center gap-2">
								<Label class="text-right">{{ t("config.import-config.types.env.name") }}</Label>
								<Input v-model="systemConfigName" class="col-span-3" />
							</div>
						</CardContent>
						<CardFooter class="justify-center">
							<Button :disabled="busy || envImportDisabled" @click="importFromSystem">
								{{ t("config.import-config.text") }}
							</Button>
						</CardFooter>
					</Card>
				</TabsContent>

				<TabsContent value="file">
					<Card>
						<CardHeader class="items-center">
							<CardTitle>{{ t("config.import-config.types.file.text") }}</CardTitle>
							<CardDescription>
								{{ t("config.import-config.types.file.description") }}
							</CardDescription>
						</CardHeader>
						<CardContent class="space-y-2">
							<div class="grid grid-cols-4 items-center gap-2">
								<Label class="text-right">{{ t("config.import-config.types.file.name") }}</Label>
								<Input v-model="fileConfigName" type="text" class="col-span-3" />
							</div>
							<div class="grid grid-cols-4 items-center gap-2">
								<Label class="text-right">{{ t("config.import-config.types.file.file") }}</Label>
								<LocalFileInput
									v-model="filePath"
									type="file"
									:placeholder="t('config.import-config.types.file.file')"
									class="col-span-3"
								/>
							</div>
						</CardContent>
						<CardFooter class="justify-center">
							<Button :disabled="busy" @click="importFromFile">
								{{ t("config.import-config.text") }}
							</Button>
						</CardFooter>
					</Card>
				</TabsContent>

				<TabsContent value="url">
					<Card>
						<CardHeader class="items-center">
							<CardTitle>{{ t("config.import-config.types.url.text") }}</CardTitle>
							<CardDescription>
								{{ t("config.import-config.types.url.description") }}
							</CardDescription>
						</CardHeader>
						<CardContent class="space-y-2">
							<div class="grid grid-cols-4 items-center gap-2">
								<Label class="text-right">{{ t("config.import-config.types.url.name") }}</Label>
								<Input v-model="urlConfigName" type="text" class="col-span-3" />
							</div>
							<div class="grid grid-cols-4 items-center gap-2">
								<Label class="text-right">{{ t("config.import-config.types.url.url") }}</Label>
								<Input v-model="url" type="url" class="col-span-3" />
							</div>
						</CardContent>
						<CardFooter class="justify-center">
							<Button :disabled="busy" @click="importFromUrl">
								{{ t("config.import-config.text") }}
							</Button>
						</CardFooter>
					</Card>
				</TabsContent>
			</Tabs>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { Import } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { computed, inject, type Ref, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { LocalFileInput } from "@/components/common";
import { Button } from "@/components/ui/button";
import {
	Card,
	CardContent,
	CardDescription,
	CardFooter,
	CardHeader,
	CardTitle,
} from "@/components/ui/card";
import {
	Dialog,
	DialogContent,
	DialogDescription,
	DialogHeader,
	DialogTitle,
	DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { usePlatformCapabilities } from "@/composables/usePlatformCapabilities";
import { EnvironmentVariableScope, getEnvironmentVariableScopeList } from "@/constants";
import { errorMessage } from "@/lib/tauri";
import type { EnvConfig, Res, VariableGroup } from "@/types";
import { DefaultValue } from "@/types/defaultValue";
import { validateUrl } from "@/utils/ValidateUtil";

const { t } = useI18n();
const scopesList = getEnvironmentVariableScopeList(t);
const emit = defineEmits(["reload"]);
const capabilities = usePlatformCapabilities();
const envImportDisabled = computed(
	() => capabilities.value !== null && !capabilities.value.supportsEnvRead,
);

const dialogOpen = ref(false);
const busy = ref(false);
const systemConfigName = ref("");
const systemScope = ref(EnvironmentVariableScope.USER);
const fileConfigName = ref("");
const urlConfigName = ref("");
const filePath = ref("");
const url = ref("");

const envConfigs = inject<Ref<EnvConfig[]>>("envConfigs");
const checkConfigNameHasExists = inject<
	(configName: string, excludeConfigId: string | undefined, title: string) => Promise<boolean>
>("checkConfigNameHasExists");

const currentSort = computed(() => {
	return envConfigs?.value?.length
		? Math.max(...envConfigs.value.map((item) => Number(item.sort ?? 0))) + 1
		: 1;
});

const init = () => {
	systemConfigName.value = "";
	fileConfigName.value = "";
	urlConfigName.value = "";
	filePath.value = "";
	url.value = "";
};

const setGroupsForEnvConfig = (config: EnvConfig, envs: Map<string, string>) => {
	const group: VariableGroup = {
		...DefaultValue.variableGroup(),
		id: "",
		configId: config.id,
		name: `${t("common.default")}-${t("envGroup.text")}`,
		sort: 1,
		variables: Array.from(envs).map(([key, value], index) => ({
			...DefaultValue.environmentVariable(),
			id: "",
			key,
			value,
			sort: index + 1,
		})),
	};
	config.groups = [...(config.groups || []), group];
};

const createEnvConfig = async (title: string, config: EnvConfig) => {
	const res = await invoke<Res<string>>("create_env_config_transaction", { config });
	if (res.code !== "200") {
		throw new Error(res.message || t("message.failure"));
	}
	emit("reload");
	toast.success(title, { description: t("message.success") });
	dialogOpen.value = false;
};

const validateName = async (
	name: string,
	title: string,
	emptyMessage: string,
): Promise<boolean> => {
	if (!name.trim()) {
		toast.warning(title, { description: emptyMessage });
		return false;
	}
	if (checkConfigNameHasExists) {
		const exists = await checkConfigNameHasExists(name.trim(), undefined, title);
		if (exists) {
			return false;
		}
	}
	return true;
};

const importFromSystem = async () => {
	const title = `${t("operate.import")}${t("config.import-config.types.env.text")}`;
	if (!systemScope.value) {
		toast.warning(title, { description: t("env.error.checkScope") });
		return;
	}
	if (!(await validateName(systemConfigName.value, title, t("config.error.nameNotEmpty")))) {
		return;
	}
	busy.value = true;
	try {
		const res = await invoke<Res<Record<string, string>>>("get_os_environment_variables", {
			scope: systemScope.value,
		});
		if (res.code !== "200" || !res.data) {
			throw new Error(res.message || t("message.error"));
		}
		const scopeLabel = scopesList.find((item) => item.value === systemScope.value)?.label;
		const config: EnvConfig = {
			...DefaultValue.envConfig(),
			id: "",
			scope: systemScope.value as EnvironmentVariableScope,
			name: systemConfigName.value.trim(),
			description: `${t("config.import-config.text")}-${t("config.import-config.types.env.text")}(${scopeLabel})`,
			isActive: false,
			sort: currentSort.value,
		};
		setGroupsForEnvConfig(config, new Map(Object.entries(res.data)));
		await createEnvConfig(title, config);
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	} finally {
		busy.value = false;
	}
};

const importFromFile = async () => {
	const title = `${t("config.import-config.text")}-${t("config.import-config.types.file.text")}`;
	if (!fileConfigName.value.trim()) {
		toast.warning(title, {
			description: `${t("config.import-config.types.file.name")}${t("message.not-empty")}`,
		});
		return;
	}
	if (!filePath.value.trim()) {
		toast.warning(title, {
			description: `${t("config.import-config.types.file.file")}${t("message.not-empty")}`,
		});
		return;
	}
	if (!(await validateName(fileConfigName.value, title, t("config.error.nameNotEmpty")))) {
		return;
	}
	busy.value = true;
	try {
		const res = await invoke<Res<void>>("import_env_config_from_file", {
			configName: fileConfigName.value.trim(),
			filePath: filePath.value.trim(),
		});
		if (res.code !== "200") {
			throw new Error(res.message || t("message.failure"));
		}
		emit("reload");
		toast.success(title, { description: t("message.success") });
		dialogOpen.value = false;
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	} finally {
		busy.value = false;
	}
};

const importFromUrl = async () => {
	const title = `${t("config.import-config.text")}-${t("config.import-config.types.url.text")}`;
	if (!urlConfigName.value.trim()) {
		toast.warning(title, {
			description: `${t("config.import-config.types.url.name")}${t("message.not-empty")}`,
		});
		return;
	}
	if (!url.value.trim()) {
		toast.warning(title, {
			description: `${t("config.import-config.types.url.url")}${t("message.not-empty")}`,
		});
		return;
	}
	if (!validateUrl(url.value)) {
		toast.warning(title, {
			description: `${t("config.import-config.types.url.url")}${t("message.error-format")}`,
		});
		return;
	}
	if (!(await validateName(urlConfigName.value, title, t("config.error.nameNotEmpty")))) {
		return;
	}
	busy.value = true;
	try {
		const res = await invoke<Res<void>>("import_env_config_from_url", {
			configName: urlConfigName.value.trim(),
			url: url.value.trim(),
		});
		if (res.code !== "200") {
			throw new Error(res.message || t("message.failure"));
		}
		emit("reload");
		toast.success(title, { description: t("message.success") });
		dialogOpen.value = false;
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	} finally {
		busy.value = false;
	}
};

watch(dialogOpen, (newValue) => {
	if (!newValue) {
		init();
	}
});
</script>
