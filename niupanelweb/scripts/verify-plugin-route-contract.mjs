import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const files = [
  "src/stores/workspace.ts",
  "src/views/modules/AgentsGateway.vue",
];

const failures = [];

for (const relativePath of files) {
  const content = readFileSync(resolve(root, relativePath), "utf8");
  if (!content.includes("@/utils/pluginRoutes")) {
    failures.push(`${relativePath} must import shared plugin route utilities`);
  }
  if (/const\s+queryFromSearch\s*=/.test(content)) {
    failures.push(`${relativePath} must not redeclare queryFromSearch`);
  }
  if (/const\s+normalizePluginRoute\s*=/.test(content)) {
    failures.push(`${relativePath} must not redeclare normalizePluginRoute`);
  }
}

const applicationEntries = [
  "src/views/modules/Apps.vue",
  "src/views/modules/extensions/composables/useExtensionManager.ts",
];
for (const relativePath of applicationEntries) {
  const content = readFileSync(resolve(root, relativePath), "utf8");
  if (!content.includes("pluginPageLocation")) {
    failures.push(
      `${relativePath} must use a panel plugin location, not an internal plugin path`,
    );
  }
}

const agentsGateway = readFileSync(
  resolve(root, "src/views/modules/AgentsGateway.vue"),
  "utf8",
);
if (!agentsGateway.includes('router.push({ name: "extensions" })')) {
  failures.push(
    "the Agents fallback must open the extensions module, not a removed settings tab",
  );
}

if (failures.length > 0) {
  console.error(
    `Plugin route contract verification failed:\n- ${failures.join("\n- ")}`,
  );
  process.exit(1);
}

console.log(
  `Plugin route contract verification passed (${files.length + applicationEntries.length} files).`,
);
