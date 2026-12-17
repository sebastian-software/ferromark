import { getOxlintConfig } from "eslint-config-setup";
import { defineConfig, type OxlintConfig } from "oxlint";

// eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- getOxlintConfig() is not yet typed against oxlint's own OxlintConfig
const config = getOxlintConfig({ node: true }) as OxlintConfig;

config.ignorePatterns = [
  "**/dist/**",
  "build/**",
  ".react-router/**",
  "app/routes.ts",
  "coverage/**",
  "node_modules/**",
];

// Same content exemption as eslint.config.ts: copy length is not code complexity.
config.overrides = [
  ...(config.overrides ?? []),
  {
    files: ["app/routes/**/*.tsx", "app/routes/**/*.mdx", "app/components/*-sections.tsx"],
    rules: { "max-lines": "off", "max-lines-per-function": "off" },
  },
];

export default defineConfig(config);
