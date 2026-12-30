// The TypeScript rules of docs/CODE_QUALITY.md (GATE-5). What broke them before the linter came is counted in
// eslint-suppressions.json, which may only shrink: `npm run lint -- --prune-suppressions` after a repair.
import query from "@tanstack/eslint-plugin-query";
import hooks from "eslint-plugin-react-hooks";
import sonarjs from "eslint-plugin-sonarjs";
import { defineConfig, globalIgnores } from "eslint/config";
import ts from "typescript-eslint";

export default defineConfig(
  globalIgnores(["dist", "src-tauri", "src/generated", "src/test", "*.config.*"]),
  {
    files: ["src/**/*.{ts,tsx}"],
    extends: [ts.configs.strictTypeChecked, hooks.configs.flat.recommended, query.configs["flat/recommended"]],
    languageOptions: { parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname } },
    linterOptions: { reportUnusedDisableDirectives: "error" },
    plugins: { sonarjs },
    rules: {
      "sonarjs/cognitive-complexity": ["error", 15],
      eqeqeq: ["error", "always", { null: "ignore" }],
      "no-console": "error",
      // A warning in the preset, and a warning neither blocks nor is counted.
      "react-hooks/exhaustive-deps": "error",
      // An async `onSubmit` that catches its own errors is how the forms are written.
      "@typescript-eslint/no-misused-promises": ["error", { checksVoidReturn: { attributes: false } }],
      // `request<void>(…)` is how a call that answers nothing is written.
      "@typescript-eslint/no-invalid-void-type": "off",
      // Style only, and most of the noise.
      "@typescript-eslint/no-confusing-void-expression": "off",
      "@typescript-eslint/restrict-template-expressions": "off",
    },
  },
);
