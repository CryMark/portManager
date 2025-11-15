// src/main.ts
import { createApp } from 'vue'
import App from './App.vue'

import { createPinia } from 'pinia'
import { createRouter, createWebHashHistory } from 'vue-router'
import noContextMenu from './directives/noContextMenu'

// 路由配置
import routes from './router/index'


// 创建 App 实例
const app = createApp(App)

// 安装插件
app.use(createPinia())

const router = createRouter({
  history: createWebHashHistory(), // 推荐用于 Tauri
  routes
})
app.use(router)
app.use(noContextMenu)

// 挂载 App
app.mount('#app')
