<template>
	<Dialog v-model:open="open">
		<DialogTrigger as-child>
			<Button
				:disabled="disabled"
				:title="disabled ? t('common.unsupported-platform') : undefined"
				@click="open = true"
			>
				<Undo2 />
				{{ t("header.recover.text") }}
			</Button>
		</DialogTrigger>
		<DialogContent>
			<DialogHeader>
				<DialogTitle>{{ t("header.recover.text") }}</DialogTitle>
				<DialogDescription>
					{{ t("header.recover.description") }}
					<span class="block text-destructive font-semibold">
						{{ t("header.recover.warning") }}
					</span>
				</DialogDescription>
			</DialogHeader>
			<div class="grid gap-4 py-4">
				<div class="grid grid-flow-row gap-4">
					<Label class="text-left text-base font-bold">
						{{ t("env.scope.text") }}
						<span class="text-sm text-muted-foreground font-normal">
							{{ t("env.scope.description") }}
						</span>
					</Label>
					<RadioGroup v-model="scope" orientation="vertical">
						<div
							v-for="item in scopesList"
							:key="item.value"
							class="flex items-center space-x-2"
						>
							<RadioGroupItem :id="`recover-scope-${item.value}`" :value="item.value" />
							<Label :for="`recover-scope-${item.value}`">{{ item.label }}</Label>
						</div>
					</RadioGroup>
				</div>
				<div class="grid grid-cols-4 items-center gap-4">
					<Label class="text-right">{{ t("header.recover.file") }}</Label>
					<LocalFileInput
						v-model="file"
						type="file"
						:placeholder="t('header.recover.file')"
						class="col-span-3"
					/>
				</div>
			</div>
			<DialogFooter>
				<Button :disabled="recovering" @click="onRecover">
					{{ t("header.recover.text") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { Undo2 } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { LocalFileInput } from "@/components/common";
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
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { usePlatformCapabilities } from "@/composables/usePlatformCapabilities";
import { EnvironmentVariableScope, getEnvironmentVariableScopeList } from "@/constants";
import { confirmAction, errorMessage } from "@/lib/tauri";
import type { Res } from "@/types";

const { t } = useI18n();
const capabilities = usePlatformCapabilities();
const disabled = computed(() => capabilities.value !== null && !capabilities.value.supportsRecover);
const open = ref(false);
const recovering = ref(false);
const scope = ref(EnvironmentVariableScope.USER);
const file = ref("");
const scopesList = getEnvironmentVariableScopeList(t);

const init = () => {
	scope.value = EnvironmentVariableScope.USER;
	file.value = "";
};

const onRecover = async () => {
	const title = t("header.recover.text");
	if (!file.value.trim()) {
		toast.warning(title, { description: t("header.recover.error.fileNotEmpty") });
		return;
	}
	if (!scope.value) {
		toast.warning(title, { description: t("header.recover.error.scopeNotEmpty") });
		return;
	}
	const confirmed = await confirmAction(title, t("header.recover.confirm"));
	if (!confirmed) {
		return;
	}
	recovering.value = true;
	try {
		const res = await invoke<Res<void>>("recover_os_environment_variables", {
			backupFile: file.value,
			scope: scope.value,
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
		recovering.value = false;
	}
};

watch(open, (newValue) => {
	if (newValue) {
		init();
	}
});
</script>
