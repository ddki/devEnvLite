<template>
	<div class="h-full w-full grid grid-rows-[3.5rem_1fr]">
		<div class="flex flex-row justify-between items-center px-2 border-b">
			<div class="flex flex-row gap-1 items-center min-w-0">
				<CircleCheckBig class="text-destructive shrink-0" v-if="config.isActive" />
				<span class="truncate">{{ config.name }}</span>
				<span class="text-ellipsis text-nowrap overflow-hidden text-muted-foreground text-xs">
					{{ config.description }}
				</span>
			</div>
			<EditVariableGroup operate="new" :configId="config.id">
				<Button variant="outline">
					<Blocks />
					{{ `${t("operate.new")}${t("envGroup.text")}` }}
				</Button>
			</EditVariableGroup>
		</div>
		<ScrollArea class="h-full w-full p-2 overflow-hidden">
			<p v-if="variableGroupListState.length === 0" class="text-center text-sm text-muted-foreground">
				{{ t("envGroup.emptyText") }}
			</p>
			<div class="grid grid-flow-row gap-1">
				<VariableGroupComponent
					v-for="group in variableGroupListState"
					:key="group.id"
					:data="group"
				/>
			</div>
		</ScrollArea>
	</div>
</template>

<script setup lang="ts">
import { Blocks, CircleCheckBig } from "@lucide/vue";
import { invoke } from "@tauri-apps/api/core";
import { provide, type Ref, ref, toRef, toRefs, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";
import { EditVariableGroup, VariableGroup as VariableGroupComponent } from "@/components/envs";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { errorMessage } from "@/lib/tauri";
import type { EnvConfig, Res, VariableGroup } from "@/types";

interface Props {
	config: EnvConfig;
}
const props = defineProps<Props>();
const { config } = toRefs(props);
const { t } = useI18n();
const variableGroupListState = ref<VariableGroup[]>([]);

const loadVariableGroupList = async (configId: string | undefined) => {
	const title = `${t("operate.query")}${t("envGroup.text")}`;
	if (!configId) {
		variableGroupListState.value = [];
		return;
	}
	try {
		const res = await invoke<Res<VariableGroup[]>>("list_variable_groups_with_variables", {
			configId,
		});
		if (res.code === "200") {
			variableGroupListState.value = res.data || [];
		} else {
			toast.error(title, { description: res.message || t("message.error") });
		}
	} catch (err) {
		toast.error(title, { description: errorMessage(err) });
	}
};

watch(
	() => config.value.id,
	(configId) => {
		void loadVariableGroupList(configId);
	},
	{ immediate: true },
);

provide("configId", toRef(config.value, "id"));
provide("reloadVariableGroupList", () => loadVariableGroupList(config.value.id));
provide<Ref<VariableGroup[]>>("variableGroupList", variableGroupListState);
</script>
