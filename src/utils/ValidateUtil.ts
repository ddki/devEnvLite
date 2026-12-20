import type { EnvConfig } from "@/types";

const validateUrl = (url: string) => {
	try {
		const parsed = new URL(url.trim());
		return parsed.protocol === "http:" || parsed.protocol === "https:";
	} catch {
		return false;
	}
};

// 检查环境变量配置名称是否存在
const checkConfigNameExists = (
	envConfigs: EnvConfig[],
	excludeId: string | undefined,
	newName: string,
): boolean => {
	return (
		envConfigs
			?.filter((item) => item.id !== excludeId)
			.map((item) => item.name)
			.includes(newName) || false
	);
};

export { checkConfigNameExists, validateUrl };
