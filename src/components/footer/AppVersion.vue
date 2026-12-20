<script setup lang="ts">
import { Tag } from "@lucide/vue";
import { getAppVersion } from "@/lib/tauri";

const appVersion = await getAppVersion();
</script>

<template>
	<span class="grid grid-flow-col gap-1 items-center">
		<Tag class="h-4 w-4" />
		<span>v{{ appVersion }}</span>
	</span>
</template>
