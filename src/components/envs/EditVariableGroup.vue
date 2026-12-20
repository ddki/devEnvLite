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
						<Label for="group-name">{{ t("envGroup.name") }}</Label>
						<Input
							id="group-name"
							v-model.trim="data.name"
							type="text"
							:placeholder="t('envGroup.name')"
							class="col-span-2 h-8"
						/>
					</div>
					<div class="grid grid-cols-3 items-center gap-4">
						<Label for="group-description">{{ t("envGroup.description") }}</Label>
						<Textarea
							id="group-description"
							v-model="data.description"
							:placeholder="t('envGroup.description')"
							class="col-span-2 min-h-16"
						/>
					</div>
					<div class="grid grid-cols-3 items-center gap-4">
						<Label for="group-sort">{{ t("envGroup.sort") }}</Label>
						<Input
							id="group-sort"
							v-model="data.sort"
							type="number"
							:placeholder="t('envGroup.sort')"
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
import { Textarea } from "@/components/ui/textarea";
import { errorMessage } from "@/lib/tauri";
import type { Res, VariableGroup } from "@/types";
import { DefaultValue } from "@/types/defaultValue";

const { t } = useI18n();

interface Prop {
	configId: string;
	id?: string;
	operate: "edit" | "new";
}
const props = defineProps<Prop>();

const open = ref(false);
const saving = ref(false);
const reloadVariableGroupList: () => Promise<void> =
	inject("reloadVariableGroupList") || (async () => {});
const variableGroupList = inject<Ref<VariableGroup[]>>("variableGroupList");
const data = ref<VariableGroup>({ ...DefaultValue.variableGroup() });

const title = computed(() =>
	props.operate === "new"
		? `${t("operate.new")}${t("envGroup.text")}`
		: `${t("operate.edit")}${t("envGroup.text")}`,
);

const currentSort = computed(() => {
	return variableGroupList?.value?.length
		? Math.max(...variableGroupList.value.map((item) => Number(item.sort ?? 0))) + 1
		: 1;
});

const onClear = () => {
	data.value = {
		...DefaultValue.variableGroup(),
		id: "",
		configId: props.configId,
		sort: currentSort.value,
	};
};

const checkVariableGroupNameExists = (excludeId: string | undefined, newName: string) => {
	return (variableGroupList?.value || [])
		.filter((item) => item.id !== excludeId)
		.some((item) => item.name === newName);
};

const save = async () => {
	const isNew = props.operate === "new";
	const payload: VariableGroup = {
		...DefaultValue.variableGroup(),
		...data.value,
		name: data.value.name.trim(),
		description: data.value.description?.trim(),
		sort: Number(data.value.sort ?? 0) || 0,
		configId: data.value.configId || props.configId,
	};
	const res = await invoke<Res<string | void>>(
		isNew ? "create_variable_group" : "update_variable_group",
		{ group: payload },
	);
	if (res.code !== "200") {
		throw new Error(res.message || t("message.failure"));
	}
	await reloadVariableGroupList();
	if (!isNew) {
		toast.success(title.value, { description: t("message.success") });
	}
	open.value = false;
};

const onSave = async () => {
	const titleText = title.value;
	if (!data.value.configId) {
		toast.warning(titleText, { description: t("envGroup.error.selectConfig") });
		return;
	}
	if (!data.value.name.trim()) {
		toast.warning(titleText, { description: t("envGroup.error.nameNotEmpty") });
		return;
	}
	if (checkVariableGroupNameExists(data.value.id, data.value.name.trim())) {
		toast.warning(titleText, { description: t("envGroup.error.nameExists") });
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

const loadVariableGroup = async (id: string) => {
	try {
		const res = await invoke<Res<VariableGroup>>("get_variable_group", { id });
		if (res.code === "200" && res.data) {
			data.value = { ...res.data };
		} else {
			throw new Error(res.message || t("message.failure"));
		}
	} catch (err) {
		toast.error(`${t("operate.query")}${t("envGroup.text")}`, {
			description: errorMessage(err),
		});
	}
};

watch(open, async (newValue) => {
	if (!newValue) {
		return;
	}
	if (props.operate === "edit" && props.configId && props.id) {
		await loadVariableGroup(props.id);
	} else {
		onClear();
	}
});
</script>
