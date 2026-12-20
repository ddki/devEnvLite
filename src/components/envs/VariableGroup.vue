<template>
	<div class="grid grid-flow-col grid-cols-1 gap-2 justify-between items-center px-2 hover:bg-secondary rounded-md">
		<div class="grid grid-flow-col gap-2 justify-start items-center" @click="showItems = !showItems">
			<PanelBottomClose class="h-4 w-4" v-if="showItems" />
			<PanelBottomOpen class="h-4 w-4" v-else />
			<div class="grid grid-flow-col gap-2 w-full justify-start items-center">
				<span>{{ props.data.name }} ({{ props.data.variables?.length || 0 }})</span>
				<span class="text-ellipsis text-nowrap overflow-hidden text-muted-foreground text-xs">
					{{ props.data.description }}
				</span>
			</div>
		</div>
		<div class="grid grid-flow-col items-center">
			<CreateEnvironmentVariable
				operate="new"
				:groupId="id"
				:maxSort="maxSort"
				:reload="reloadVariableGroupList"
			>
				<Button variant="ghost" size="icon" :title="t('env.new')">
					<ListPlus class="h-4 w-4" />
				</Button>
			</CreateEnvironmentVariable>
			<EditVariableGroup operate="edit" :configId="configId" :id="props.data.id">
				<Button variant="ghost" size="icon" :title="t('operate.edit')">
					<Pencil class="h-4 w-4" />
				</Button>
			</EditVariableGroup>
			<Button
				variant="ghost"
				size="icon"
				:title="t('operate.delete')"
				@click="dropdownMenuDelete(props.data)"
			>
				<Trash2 class="h-4 w-4 text-destructive" />
			</Button>
		</div>
	</div>
	<ScrollArea class="h-full w-full px-2 overflow-hidden" v-if="showItems">
		<div class="grid grid-flow-row items-center gap-1">
			<EnvironmentVariable
				v-for="variable in props.data.variables"
				:key="variable.id"
				:groupId="id"
				:data="variable"
			/>
			<p v-if="!props.data.variables?.length" class="py-1 pl-8 text-xs text-muted-foreground">
				{{ t("env.empty") }}
			</p>
		</div>
	</ScrollArea>
</template>

<script setup lang="ts">
import { ListPlus, PanelBottomClose, PanelBottomOpen, Pencil, Trash2 } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { computed, inject, ref } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { confirmAction, errorMessage } from "@/lib/tauri";
import type { Res, VariableGroup } from "@/types";
import {
	EditEnvironmentVariable as CreateEnvironmentVariable,
	EditVariableGroup,
	EnvironmentVariable,
} from ".";

interface Props {
	data: VariableGroup;
}
const props = defineProps<Props>();
const { t } = useI18n();
const showItems = ref(false);

const id = computed(() => props.data.id || "");
const configId = computed(() => props.data.configId || "");
const maxSort = computed(() => {
	const sorts = (props.data.variables || []).map((item) => Number(item.sort ?? 0));
	return sorts.length ? Math.max(...sorts) : 0;
});

const reloadVariableGroupList: () => Promise<void> =
	inject("reloadVariableGroupList") || (async () => {});

const dropdownMenuDelete = async (data: VariableGroup) => {
	const title = `${t("operate.delete")}${t("envGroup.text")}`;
	if (!data.id) {
		toast.error(title, { description: `${t("envGroup.id")}${t("message.not-empty")}` });
		return;
	}
	const confirmed = await confirmAction(title, t("common.confirm-delete"));
	if (!confirmed) {
		return;
	}
	try {
		const res = await invoke<Res<void>>("delete_variable_group", { id: data.id });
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
</script>
