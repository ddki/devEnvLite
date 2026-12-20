<template>
	<Dialog v-model:open="open">
		<DialogTrigger as-child>
			<slot />
		</DialogTrigger>
		<DialogContent>
			<DialogHeader>
				<DialogTitle>{{ title }}</DialogTitle>
				<DialogDescription />
			</DialogHeader>
			<div class="grid gap-3">
				<div class="grid grid-cols-3 items-center gap-4">
					<Label for="env-key">{{ t("env.key") }}</Label>
					<Input
						id="env-key"
						v-model="data.key"
						type="text"
						:placeholder="t('env.key')"
						class="col-span-2 h-8"
					/>
				</div>
				<div class="grid grid-cols-3 items-center gap-4">
					<Label for="env-value">{{ t("env.value") }}</Label>
					<Textarea
						id="env-value"
						v-model="data.value"
						:placeholder="t('env.value')"
						class="col-span-2 min-h-16"
					/>
				</div>
				<div class="grid grid-cols-3 items-center gap-4">
					<Label for="env-description">{{ t("env.description") }}</Label>
					<Textarea
						id="env-description"
						v-model="data.description"
						:placeholder="t('env.description')"
						class="col-span-2 min-h-16"
					/>
				</div>
				<div class="grid grid-cols-3 items-center gap-4">
					<Label for="env-sort">{{ t("env.sort") }}</Label>
					<Input
						id="env-sort"
						v-model="data.sort"
						type="number"
						:placeholder="t('env.sort')"
						class="col-span-2 h-8"
					/>
				</div>
			</div>
			<DialogFooter>
				<Button variant="secondary" :disabled="saving" @click="onClear">
					{{ t("operate.clear") }}
				</Button>
				<Button :disabled="saving" @click="onSave">
					{{ t("operate.save") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { computed, inject, ref, watch } from "vue";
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
import { Textarea } from "@/components/ui/textarea";
import { errorMessage } from "@/lib/tauri";
import type { EnvironmentVariable, Res } from "@/types";
import { DefaultValue } from "@/types/defaultValue";

const { t } = useI18n();

interface Prop {
	id?: string;
	groupId: string;
	maxSort?: number;
	operate: "edit" | "new";
	reload?: () => Promise<void>;
}
const props = withDefaults(defineProps<Prop>(), {
	maxSort: 0,
});

const open = ref(false);
const saving = ref(false);
const data = ref<EnvironmentVariable>({ ...DefaultValue.environmentVariable() });

const title = computed(() =>
	props.operate === "new"
		? `${t("operate.new")}${t("env.text")}`
		: `${t("operate.edit")}${t("env.text")}`,
);

const injectedReload = inject<(() => Promise<void>) | undefined>(
	"reloadVariableGroupList",
	undefined,
);
const reloadVariableGroupList: () => Promise<void> =
	props.reload || injectedReload || (async () => {});

const onClear = () => {
	data.value = {
		...DefaultValue.environmentVariable(),
		id: "",
		sort: props.maxSort + 1,
	};
};

const checkVariableKeyExists = async (key: string): Promise<boolean> => {
	try {
		const res = await invoke<Res<boolean>>("check_variable_key_exists_in_config", {
			groupId: props.groupId,
			excludeVariableId: props.id,
			key,
		});
		if (res.code === "200") {
			if (res.data) {
				toast.warning(title.value, { description: t("env.error.keyExists") });
				return true;
			}
			return false;
		}
		toast.error(title.value, { description: res.message || t("message.error") });
		return true;
	} catch (err) {
		toast.error(title.value, { description: errorMessage(err) });
		return true;
	}
};

const buildPayload = (): EnvironmentVariable => ({
	...DefaultValue.environmentVariable(),
	...data.value,
	key: data.value.key.trim(),
	description: data.value.description?.trim(),
	sort: Number(data.value.sort ?? 0) || 0,
});

const save = async () => {
	const isNew = props.operate === "new";
	const payload = buildPayload();
	const res = await invoke<Res<string | void>>(
		isNew ? "create_environment_variable" : "update_environment_variable",
		{
			groupId: props.groupId,
			variable: payload,
		},
	);
	if (res.code !== "200") {
		throw new Error(res.message || t("message.error"));
	}
	toast.success(title.value, { description: t("message.success") });
	await reloadVariableGroupList();
	open.value = false;
};

const onSave = async () => {
	const titleText = title.value;
	if (!data.value.key.trim()) {
		toast.warning(titleText, { description: t("env.error.keyNotEmpty") });
		return;
	}
	saving.value = true;
	try {
		if (await checkVariableKeyExists(data.value.key.trim())) {
			return;
		}
		await save();
	} catch (err) {
		toast.error(titleText, { description: errorMessage(err) });
	} finally {
		saving.value = false;
	}
};

const loadVariable = async (id: string) => {
	try {
		const res = await invoke<Res<EnvironmentVariable>>("get_environment_variable", { id });
		if (res.code === "200" && res.data) {
			data.value = { ...res.data };
		} else {
			throw new Error(res.message || t("message.failure"));
		}
	} catch (err) {
		toast.error(`${t("operate.query")}${t("env.text")}`, { description: errorMessage(err) });
	}
};

watch(open, async (newValue) => {
	if (!newValue) {
		return;
	}
	if (props.operate === "edit" && props.groupId && props.id) {
		await loadVariable(props.id);
	} else {
		onClear();
	}
});
</script>
