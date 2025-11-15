import { defineConfig } from "vite"
import vue from "@vitejs/plugin-vue"
import path from "path" // ✅ 引入 Node path 模块

const host = process.env.TAURI_DEV_HOST

export default defineConfig(async () => ({
  plugins: [vue()],

  resolve: {
    alias: {
      '@': path.resolve(__dirname, 'src') // ✅ 设置 @ -> src 目录别名
    }
  },

  clearScreen: false,

  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}))
