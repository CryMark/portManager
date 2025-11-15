<template>
  <n-layout has-sider style="height: 100vh;">
    <n-layout-sider
      bordered
      :width="collapsed ? 64 : 240"
      :collapsed-width="64"
      v-model:collapsed="collapsed"
      show-trigger
      collapse-mode="width"
      :native-scrollbar="false"
      :collapsed-icon-size="22"
    >
      <n-menu
        :options="menuOptions"
        :default-expanded-keys="['submenu1']"
        @update:value="handleMenuSelect"
        :collapsed="collapsed"
        :collapsed-width="64"
        :collapsed-icon-size="22"
      />
    </n-layout-sider>
    <n-layout-content>
      <n-message-provider>
        <n-dialog-provider>
          <router-view />
        </n-dialog-provider>
      </n-message-provider>
    </n-layout-content>
  </n-layout>
</template>

<script setup lang="ts">
import { NMenu, NLayoutSider, NLayout, NLayoutContent, NMessageProvider, NDialogProvider } from 'naive-ui'
import { useRouter } from 'vue-router'
import { ref } from 'vue'

const router = useRouter()
const collapsed = ref(false)

const menuOptions = [
  {
    label: '首页',
    key: '/',
    defaultActive: true
  },
  {
  label: '端口信息',
  key: '/PortInfo',
},
{
  label: '端口设置',
  key: '/port-setting',
},

  // {
  //   label: '端口工具',
  //   key: '/port',
  // },
  // {
  //   label: '系统工具',
  //   key: '/tools',
  //   children: [
  //     { label: '防火墙设置', key: '/firewall' }
  //   ]
  // }
]

const handleMenuSelect = (key: string) => {
  router.push(key)
}
</script>