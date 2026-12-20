<template>
	<Dialog v-model:open="open">
		<DialogTrigger as-child>
			<Button
				:disabled="disabled"
				:title="disabled ? t('common.unsupported-platform') : undefined"
				@click="open = true"
			>
				<Blocks />
				{{ t("header.collate.text") }}
			</Button>
		</DialogTrigger>
		<DialogContent class="grid-rows-[auto_minmax(0,1fr)_auto] max-h-[90dvh]">
			<DialogHeader>
				<DialogTitle>{{ t("header.collate.text") }}</DialogTitle>
				<DialogDescription>
					{{ t("header.collate.description") }}
				</DialogDescription>
			</DialogHeader>
			<div class="grid gap-4 py-4 overflow-y-auto">
				<div class="grid grid-flow-row gap-4">
					<Label class="text-left text-base font-bold">
						{{ t("header.collate.env-scope.text") }}
						<span class="text-sm text-muted-foreground font-normal">
							{{ t("header.collate.env-scope.description") }}
						</span>
					</Label>
					<CheckboxGroupRoot v-model="scopes" @update:model-value="onScopesChange">
						<div
							v-for="item in scopesList"
							:key="item.value"
							class="flex flex-row items-center gap-2 p-1"
						>
							<Checkbox :id="`collate-scope-${item.value}`" :value="item.value" />
							<Label :for="`collate-scope-${item.value}`">{{ item.label }}</Label>
						</div>
					</CheckboxGroupRoot>
				</div>
				<div class="grid grid-flow-row gap-4">
					<Label class="text-left text-base font-bold">
						{{ t("header.collate.env-keys.text") }}
						<span class="text-sm text-muted-foreground font-normal">
							{{ t("header.collate.env-keys.description") }}
						</span>
					</Label>
					<CheckboxGroupRoot v-model="keys">
						<div
							v-for="item in keyList"
							:key="item.value"
							class="flex flex-row items-center gap-2 p-1"
						>
							<Checkbox :id="`collate-key-${item.value}`" :value="item.value" />
							<Label :for="`collate-key-${item.value}`">{{ item.label }}</Label>
						</div>
					</CheckboxGroupRoot>
				</div>
			</div>
			<DialogFooter>
				<Button :disabled="collating" @click="onCollate">
					{{ t("header.collate.text") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { Blocks } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { CheckboxGroupRoot } from "reka-ui";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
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
import { usePlatformCapabilities } from "@/composables/usePlatformCapabilities";
import { getEnvironmentVariableScopeList } from "@/constants";
import { errorMessage } from "@/lib/tauri";
import type { Res } from "@/types";

interface CheckInfo {
	label: string;
	value: string;
}

const { t } = useI18n();
const capabilities = usePlatformCapabilities();
const disabled = computed(() => capabilities.value !== null && !capabilities.value.supportsCollate);

const open = ref(false);
const collating = ref(false);
const scopes = ref<string[]>([]);
const keys = ref<string[]>([]);
const scopesList = ref<CheckInfo[]>([]);
const keyList = ref<CheckInfo[]>([]);

const init = () => {
	scopesList.value = getEnvironmentVariableScopeList(t);
	scopes.value = [];
	keys.value = [];
	keyList.value = [];
};

const onScopesChange = async (selected: string[] | undefined) => {
	const title = t("header.collate.text");
	const scopesToPass = Array.isArray(selected) ? selected : selected ? [selected] : [];
	keys.value = [];
	keyList.value = [];
	if (scopesToPass.length === 0) {
		return;
	}
	try {
		const res = await invoke<Res<string[]>>("get_os_environment_variable_keys", {
			scopes: scopesToPass,
		});
		if (res.code === "200" && res.data) {
			keyList.value = res.data.map((item) => ({ label: item, value: item }));
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	}
};

const onCollate = async () => {
	const title = t("header.collate.text");
	if (scopes.value.length === 0) {
		toast.warning(title, { description: t("header.collate.error.scopesNotEmpty") });
		return;
	}
	if (keys.value.length === 0) {
		toast.warning(title, { description: t("header.collate.error.keysNotEmpty") });
		return;
	}
	collating.value = true;
	try {
		const res = await invoke<Res<void>>("collate_os_environment_variables", {
			keys: keys.value,
			scopes: scopes.value,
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
		collating.value = false;
	}
};

watch(open, (newValue) => {
	if (newValue) {
		init();
	}
});
</script>
