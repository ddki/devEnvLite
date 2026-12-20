<script setup lang="ts">
import { File, Folder } from "@lucide/vue";
import { type DialogFilter, open } from "@tauri-apps/plugin-dialog";
import type { HTMLAttributes } from "vue";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";
import { isTauri } from "@/utils/env";

interface Props {
	type: "file" | "folder";
	placeholder?: string;
	accepts?: string[];
	class?: HTMLAttributes["class"];
	disabled?: boolean;
}
const props = withDefaults(defineProps<Props>(), { type: "file", accepts: () => ["json"] });
const model = defineModel({
	type: String,
});

const getFilePath = async () => {
	if (!isTauri()) {
		return;
	}
	const filters: DialogFilter[] = [];
	if (props.accepts && props.accepts.length > 0) {
		filters.push({
			name: "default",
			extensions: props.accepts,
		});
	}
	const file = await open({
		multiple: false,
		directory: props.type === "folder",
		filters: filters,
		defaultPath: model.value,
	});
	if (file) {
		model.value = file;
	}
};
</script>

<template>
	<div :class="cn('relative items-center', props.class)">
		<Input v-model="model" type="text" :placeholder="props.placeholder" :disabled="disabled" />
		<Button
			variant="ghost"
			size="icon"
			type="button"
			:disabled="disabled || !isTauri()"
			:title="!isTauri() ? '浏览器预览模式' : undefined"
			@click="getFilePath"
			class="absolute end-0 inset-y-0 flex items-center justify-center px-2 bg-background"
		>
			<File class="size-6 text-muted-foreground" v-if="props.type === 'file'" />
			<Folder class="size-6 text-muted-foreground" v-else />
		</Button>
	</div>
</template>
