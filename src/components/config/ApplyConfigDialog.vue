<template>
	<Dialog v-model:open="open">
		<DialogTrigger as-child>
			<Button
				:disabled="disabled"
				:title="disabled ? t('common.unsupported-platform') : undefined"
				variant="outline"
				@click="open = true"
			>
				<CircleCheckBig />
				{{ t("config.apply.text") }}
			</Button>
		</DialogTrigger>
		<DialogContent>
			<DialogHeader>
				<DialogTitle>{{ t("config.apply.text") }}</DialogTitle>
				<DialogDescription>
					{{ t("config.apply.description") }}
				</DialogDescription>
			</DialogHeader>
			<div class="text-destructive font-semibold">
				{{ t("config.apply.warning") }}
			</div>
			<DialogFooter>
				<Button :disabled="applying" @click="onApply">
					{{ t("config.apply.text") }}
				</Button>
			</DialogFooter>
		</DialogContent>
	</Dialog>
</template>

<script setup lang="ts">
import { CircleCheckBig } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { computed, ref } from "vue";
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
import { usePlatformCapabilities } from "@/composables/usePlatformCapabilities";
import { errorMessage } from "@/lib/tauri";
import type { Res } from "@/types";

const { t } = useI18n();
const capabilities = usePlatformCapabilities();
const disabled = computed(() => capabilities.value !== null && !capabilities.value.supportsApply);
const open = ref(false);
const applying = ref(false);

const onApply = async () => {
	const title = t("config.apply.text");
	applying.value = true;
	try {
		const res = await invoke<Res<void>>("apply_env_config");
		if (res.code === "200") {
			toast.success(title, { description: t("message.success") });
			open.value = false;
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	} finally {
		applying.value = false;
	}
};
</script>
