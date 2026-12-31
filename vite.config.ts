import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  base: "./", // so that the build works from any folder, as on GitHub Pages
  test: { include: ["src/**/*.test.ts"], environment: "node" },
});
