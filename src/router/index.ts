// src/router/index.ts
import type { RouteRecordRaw } from 'vue-router'
import PortInfo from '../pages/port-info.vue'
import Home from '../pages/home.vue'
import PortSetting from '../pages/port-setting.vue'

const routes: RouteRecordRaw[] = [
  {
    path: '/',
    name: 'Home',
    component: Home
  },
  {
    path: '/PortInfo',
    name: 'PortInfo',
    component: PortInfo
  },
  {
    path: '/port-setting',
    name: 'PortSetting',
    component: PortSetting
  },
//   {
//     path: '/monitor',
//     name: 'Monitor',
//     component: () => import('@/pages/MonitorPage.vue')
//   },
//   {
//     path: '/history',
//     name: 'History',
//     component: () => import('@/pages/HistoryPage.vue')
//   },
//   {
//     path: '/diagnose',
//     name: 'Diagnose',
//     component: () => import('@/pages/DiagnosePage.vue')
//   }
]

export default routes
