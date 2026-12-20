<template>
	<div class="grid grid-flow-col justify-between pl-8 pr-2 hover:bg-secondary rounded-md">
		<div class="grid grid-flow-col gap-2 justify-start items-center min-w-0">
			<Terminal class="h-4 w-4 shrink-0" />
			<div class="grid grid-flow-row h-full w-full justify-center min-w-0">
				<div class="grid grid-flow-col gap-2 w-full justify-start items-center">
					<span class="truncate font-medium">{{ props.data.key }}</span>
					<span class="text-ellipsis text-nowrap overflow-hidden text-muted-foreground text-xs">
						{{ props.data.description }}
					</span>
				</div>
				<span
					class="text-ellipsis text-nowrap overflow-hidden text-muted-foreground"
					:class="{ italic: !props.data.value }"
				>
					{{ props.data.value || t("env.value-empty") }}
				</span>
			</div>
		</div>
		<div class="grid grid-flow-col items-center">
			<EditEnvironmentVariable
				operate="edit"
				:groupId="props.groupId"
				:id="props.data.id"
				:reload="reloadVariableGroupList"
			>
				<Button variant="ghost" size="icon" :title="t('operate.edit')">
					<Pencil class="h-4 w-4" />
				</Button>
			</EditEnvironmentVariable>
			<Button
				variant="ghost"
				size="icon"
				:title="t('operate.delete')"
				@click="dropdownMenuDelete(props.data)"
			>
				<Trash2 class="h-4 w-4 text-destructive" />
			</Button>
			<DropdownMenu>
				<DropdownMenuTrigger as-child>
					<Button variant="ghost" size="icon" :title="t('operate.copy')">
						<Copy class="h-4 w-4" />
					</Button>
				</DropdownMenuTrigger>
				<DropdownMenuContent>
					<DropdownMenuItem @click="copyText(`${props.data.key}=${props.data.value}`)">
						<Copy class="mr-2 h-4 w-4" />
						<span>{{ `${t("operate.copy")}${t("env.key")}-${t("env.value")}` }}</span>
					</DropdownMenuItem>
					<DropdownMenuItem @click="copyText(props.data.key)">
						<Copy class="mr-2 h-4 w-4" />
						<span>{{ `${t("operate.copy")}${t("env.key")}` }}</span>
					</DropdownMenuItem>
					<DropdownMenuItem @click="copyText(props.data.value)">
						<Copy class="mr-2 h-4 w-4" />
						<span>{{ `${t("operate.copy")}${t("env.value")}` }}</span>
					</DropdownMenuItem>
				</DropdownMenuContent>
			</DropdownMenu>
		</div>
	</div>
</template>

<script setup lang="ts">
import { Copy, Pencil, Terminal, Trash2 } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { inject } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Button } from "@/components/ui/button";
import {
	DropdownMenu,
	DropdownMenuContent,
	DropdownMenuItem,
	DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { confirmAction, errorMessage } from "@/lib/tauri";
import type { EnvironmentVariable, Res } from "@/types";
import { EditEnvironmentVariable } from ".";

interface Props {
	groupId: string;
	data: EnvironmentVariable;
}
const props = defineProps<Props>();
const { t } = useI18n();

const injectedReload = inject<(() => Promise<void>) | undefined>(
	"reloadVariableGroupList",
	undefined,
);
const reloadVariableGroupList: () => Promise<void> = injectedReload || (async () => {});

const dropdownMenuDelete = async (data: EnvironmentVariable) => {
	const title = `${t("operate.delete")}${t("env.text")}`;
	const confirmed = await confirmAction(title, t("common.confirm-delete"));
	if (!confirmed) {
		return;
	}
	try {
		const res = await invoke<Res<void>>("delete_environment_variable", {
			groupId: props.groupId,
			id: data.id,
		});
		if (res.code === "200") {
			await reloadVariableGroupList();
			toast.success(title, { description: t("message.success") });
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	}
};

const copyText = async (text: string) => {
	try {
		await writeText(text);
		toast.success(t("message.copied"));
	} catch (err) {
		toast.error(t("message.error"), { description: errorMessage(err) });
	}
};
</script>
