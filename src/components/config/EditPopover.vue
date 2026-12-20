<template>
	<Popover v-model:open="open">
		<PopoverTrigger as-child>
			<slot />
		</PopoverTrigger>
		<PopoverContent class="w-84">
			<div class="grid gap-4">
				<div class="text-lg font-bold text-center bg-secondary p-2 rounded-md">{{ title }}</div>
				<div class="grid gap-2">
					<div class="grid grid-cols-3 items-center gap-4">
						<Label class="text-right">{{ t("config.import-config.types.env.scope") }}</Label>
						<RadioGroup v-model="data.scope" class="col-span-2">
							<div
								v-for="item in scopesList"
								:key="item.value"
								class="flex items-center space-x-2"
							>
								<RadioGroupItem :id="`config-scope-${item.value}`" :value="item.value" />
								<Label :for="`config-scope-${item.value}`">{{ item.label }}</Label>
							</div>
						</RadioGroup>
					</div>
					<div class="grid grid-cols-3 items-center gap-4">
						<Label for="config-name">{{ t("config.name") }}</Label>
						<Input
							id="config-name"
							v-model.trim="data.name"
							type="text"
							:placeholder="t('config.name')"
							class="col-span-2 h-8"
						/>
					</div>
					<div class="grid grid-cols-3 items-center gap-4">
						<Label for="config-description">{{ t("config.description") }}</Label>
						<Textarea
							id="config-description"
							v-model="data.description"
							:placeholder="t('config.description')"
							class="col-span-2 min-h-16"
						/>
					</div>
					<div class="grid grid-cols-3 items-center gap-4">
						<Label for="config-sort">{{ t("config.sort") }}</Label>
						<Input
							id="config-sort"
							v-model="data.sort"
							type="number"
							:placeholder="t('config.sort')"
							class="col-span-2 h-8"
						/>
					</div>
				</div>
				<div class="grid grid-cols-2 gap-4">
					<Button variant="secondary" :disabled="saving" @click="onClear">
						{{ t("operate.clear") }}
					</Button>
					<Button :disabled="saving" @click="onSave">
						{{ t("operate.save") }}
					</Button>
				</div>
			</div>
		</PopoverContent>
	</Popover>
</template>

<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { computed, inject, type Ref, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Textarea } from "@/components/ui/textarea";
import { getEnvironmentVariableScopeList } from "@/constants";
import { errorMessage } from "@/lib/tauri";
import type { EnvConfig, Res } from "@/types";
import { DefaultValue } from "@/types/defaultValue";
import { checkConfigNameExists } from "@/utils/ValidateUtil";

const { t } = useI18n();
const scopesList = getEnvironmentVariableScopeList(t);

interface Prop {
	id?: string;
	operate: "edit" | "new";
}
const props = defineProps<Prop>();
const emit = defineEmits(["reload"]);

const open = ref(false);
const saving = ref(false);
const data = ref<EnvConfig>({ ...DefaultValue.envConfig() });

const title = computed(() =>
	props.operate === "new"
		? `${t("operate.new")}${t("config.text")}`
		: `${t("operate.edit")}${t("config.text")}`,
);

const envConfigs = inject<Ref<EnvConfig[]>>("envConfigs");

const currentSort = computed(() => {
	return envConfigs?.value?.length
		? Math.max(...envConfigs.value.map((item) => Number(item.sort ?? 0))) + 1
		: 1;
});

const onClear = () => {
	data.value = {
		...DefaultValue.envConfig(),
		sort: props.operate === "new" ? currentSort.value : data.value.sort,
	};
};

const buildPayload = (): EnvConfig => ({
	...DefaultValue.envConfig(),
	...data.value,
	name: data.value.name.trim(),
	description: data.value.description?.trim(),
	sort: Number(data.value.sort ?? 0) || 0,
});

const save = async () => {
	const titleText = title.value;
	const isNew = props.operate === "new";
	const payload = buildPayload();
	const res = await invoke<Res<string>>(isNew ? "create_env_config" : "update_env_config", {
		config: payload,
	});
	if (res.code !== "200") {
		throw new Error(res.message || t("message.failure"));
	}
	emit("reload");
	toast.success(titleText, { description: t("message.success") });
	open.value = false;
};

const onSave = async () => {
	const titleText = title.value;
	if (!data.value.scope) {
		toast.warning(titleText, { description: t("config.error.scopesNotEmpty") });
		return;
	}
	if (!data.value.name.trim()) {
		toast.warning(titleText, { description: t("config.error.nameNotEmpty") });
		return;
	}
	if (checkConfigNameExists(envConfigs?.value || [], data.value.id, data.value.name.trim())) {
		toast.warning(titleText, { description: t("config.error.nameExists") });
		return;
	}
	saving.value = true;
	try {
		await save();
	} catch (err) {
		toast.error(titleText, { description: errorMessage(err) });
	} finally {
		saving.value = false;
	}
};

watch(open, async (newValue) => {
	if (!newValue) {
		return;
	}
	if (props.operate === "edit" && props.id) {
		try {
			const res = await invoke<Res<EnvConfig>>("get_env_config", { id: props.id });
			if (res.code === "200" && res.data) {
				data.value = { ...res.data };
			}
		} catch (err) {
			toast.error(`${t("operate.query")}${t("config.text")}`, {
				description: errorMessage(err),
			});
		}
	} else {
		onClear();
	}
});
</script>
