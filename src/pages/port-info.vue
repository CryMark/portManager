<template>
  <div class="port-monitor-container">
    <n-h2 class="page-title">本机占用端口列表</n-h2>
    <div class="control-section">
      <div class="search-bar">
        <n-input
          v-model:value="searchQuery"
          placeholder="搜索端口号..."
          clearable
          @clear="handleSearchClear"
          @keydown.enter="handleSearch"
          round
        >
          <template v-slot:prefix>
            <n-icon :component="Search" color="#7a7a8c" />
          </template>
        </n-input>
        <n-button type="primary" @click="handleSearch" class="search-btn" round>
          搜索
        </n-button>
      </div>
      
      <div class="action-bar">
        <n-button 
          type="primary" 
          @click="handleRestartWinnetService"
          :loading="restartLoading"
          class="action-btn"
          round
          ghost
        >
          <template #icon>
            <n-icon><RefreshIcon /></n-icon>
          </template>
          重启Winnet服务
        </n-button>
        <n-button 
          type="info"
          @click="refreshPortList"
          :loading="refreshLoading"
          class="action-btn"
          round
          ghost
        >
          <template #icon>
            <n-icon><SyncIcon /></n-icon>
          </template>
          刷新列表
        </n-button>
        <n-button 
          type="error"
          @click="handleReleasePorts"
          :disabled="selectedPorts.length === 0"
          :loading="releaseLoading"
          class="action-btn"
          round
          ghost
        >
          <template #icon>
            <n-icon><CloseCircleIcon /></n-icon>
          </template>
          解除占用
        </n-button>
      </div>
    </div>
    
    <n-card class="data-table-container" :bordered="false">
      <div class="table-wrapper">
        <n-data-table 
          :columns="columns" 
          :data="filteredPortList" 
          :pagination="false" 
          :loading="tableLoading"
          :row-key="(row) => `${row.port}-${row.protocol}`"
          v-model:checked-row-keys="selectedPorts"
          class="port-data-table"
          striped
          :scroll-x="1200"
          :max-height="'calc(-47.06px + 100%)'"
          :bordered="false"
        />
      </div>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { NDataTable, NH2, NButton, NInput, NIcon, useDialog, useMessage } from 'naive-ui'
import type { DataTableColumns } from 'naive-ui'
import type { PortInfo } from '@/types/port'
import { getPortList, releasePort } from '@/tauri/portBridge'
import { ref, onMounted, onUnmounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { Search } from '@vicons/ionicons5'
import { Refresh as RefreshIcon, Sync as SyncIcon, CloseCircle as CloseCircleIcon } from '@vicons/ionicons5'

const dialog = useDialog()
const message = useMessage()

// let timer: number
const portList = ref<PortInfo[]>([])
const selectedPorts = ref<Array<string>>([])
const searchQuery = ref('')
const restartLoading = ref(false)
const refreshLoading = ref(false)
const tableLoading = ref(false)
const releaseLoading = ref(false)

const columns: DataTableColumns<PortInfo> = [
  { 
    type: 'selection',
    multiple: true,
    fixed: 'left'
  },
  { title: '端口号', key: 'port' },
  { title: '协议', key: 'protocol' },
  { title: '地址', key: 'local_address' },
  { title: 'PID', key: 'pid' },
  { title: '状态', key: 'status' },
  { title: '远程地址', key:'remote_address'},
  { title: '连接方向', key:'direction'},
  { title: '进程名', key: 'process' },
]

const filteredPortList = computed(() => {
  if (!searchQuery.value) return portList.value
  return portList.value.filter(port => 
    port.port.toString() === searchQuery.value
  )
})

const restartWinnetService = async () => {
  try {
    restartLoading.value = true
    await invoke('restart_winnet_service')
    message.success('Winnet 服务重启成功')
    await refreshPortList()
  } catch (error) {
    message.error(`重启失败: ${error}`)
  } finally {
    restartLoading.value = false
  }
}

const refreshPortList = async () => {
  try {
    refreshLoading.value = true
    tableLoading.value = true
    portList.value = await getPortList()
    selectedPorts.value = []
  } catch (error) {
    message.error(`刷新失败: ${error}`)
  } finally {
    refreshLoading.value = false
    tableLoading.value = false
  }
}

const releaseSelectedPorts = async () => {
  try {
    releaseLoading.value = true
    
    // 获取选中的端口信息
    const selectedItems = portList.value.filter(port => 
      selectedPorts.value.includes(`${port.port}-${port.protocol}`)
    )
    
    // 为每个选中的端口执行释放操作
    for (const port of selectedItems) {
      try {
        if (port.pid !== null) {
          await releasePort(port.pid)
        }
        message.success(`已解除端口 ${port.port} (PID: ${port.pid})`)
      } catch (error) {
        message.error(`解除端口 ${port.port} 失败: ${error}`)
      }
    }
    
    // 刷新列表
    await refreshPortList()
  } catch (error) {
    message.error(`解除占用过程中出错: ${error}`)
  } finally {
    releaseLoading.value = false
  }
}

const handleRestartWinnetService = () => {
  const dialogInstance = dialog.warning({
    title: '确认重启 Winnet 服务',
    content: '此操作会暂时中断网络连接，确定要继续吗？',
    positiveText: '确定',
    negativeText: '取消',
    onPositiveClick: () => {
      dialogInstance.destroy()
      restartWinnetService()
      return false
    },
    onNegativeClick: () => {
      dialogInstance.destroy()
      return false
    }
  })
}

const handleReleasePorts = () => {
  const selectedItems = portList.value.filter(port => 
    selectedPorts.value.includes(`${port.port}-${port.protocol}`)
  )
  
  const content = `此操作将终止以下进程:
        ${selectedItems.map(item => 
          `<li>端口 ${item.port} (PID: ${item.pid}, 进程: ${item.process || '未知'})`
        ).join('')}确定要继续吗？`
  
  const dialogInstance = dialog.warning({
    title: '确认解除端口占用',
    content,
    positiveText: '确定',
    negativeText: '取消',
    onPositiveClick: () => {
      dialogInstance.destroy()
      releaseSelectedPorts()
      return false
    },
    onNegativeClick: () => {
      dialogInstance.destroy()
      return false
    }
  })
}

const handleSearch = () => {
  // 搜索逻辑已经在 computed 中处理
}

const handleSearchClear = () => {
  searchQuery.value = ''
}

onMounted(() => {
  refreshPortList()
  // timer = window.setInterval(refreshPortList, 5000)
})

onUnmounted(() => {
  // clearInterval(timer)
})
</script>

<style scoped>
.port-monitor-container {
  display: flex;
  flex-direction: column;
  height: 100vh;
  padding: 24px;
  box-sizing: border-box;
  gap: 16px;
  background: linear-gradient(135deg, #f5f7fa 0%, #f0f4f8 100%);
  font-family: 'Helvetica Neue', Arial, sans-serif;
}

.page-title {
  color: #2c3e50;
  font-weight: 600;
  margin: 0;
  padding-bottom: 8px;
  border-bottom: none;
  font-size: 24px;
  letter-spacing: 0.5px;
}

.control-section {
  display: flex;
  flex-direction: column;
  gap: 16px;
  background: white;
  padding: 16px;
  border-radius: 12px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.03);
}

.search-bar {
  display: flex;
  gap: 12px;
}

.search-bar .n-input {
  flex: 1;
  --n-border-color: #e1e3e7;
  --n-border-hover: #d0d3d9;
  --n-border-focus: #b8c0cc;
}

.search-btn {
  min-width: 80px;
  --n-color: #4a6fa5;
  --n-color-hover: #3a5a8c;
  --n-color-pressed: #2c4a7a;
}

.action-bar {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
}

.action-btn {
  min-width: 120px;
  transition: all 0.3s ease;
}

.action-btn:hover {
  transform: translateY(-1px);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

/* 修改.table-wrapper样式 */
.table-wrapper {
  flex: 1;
  position: relative;
  height: 100%;
  overflow: hidden;
}

/* 添加固定表头样式 */
.port-data-table :deep(.n-data-table-th) {
  position: sticky;
  top: 0;
  z-index: 2; /* 确保表头在内容之上 */
  background-color: var(--n-th-color);
}

.port-data-table :deep(.n-data-table-wrapper){
  height: 100%;
}

.port-data-table :deep(.n-data-table-base-table){
  height: 100%;
}
/* 优化数据表格容器 */
.data-table-container {
  border-radius: 12px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.03);
  background-color: #fff;
  flex: 1;
  overflow: hidden;
  border: 1px solid #e1e3e7;
  .data-table-container {
  height: 100%; /* 统一使用这个高度 */
  display: flex;
  flex-direction: column;
}
}

/* 优化表格样式 */
.port-data-table {
  --n-border-color: #e1e3e7;
  --n-th-color: #f8f9fa;
  --n-td-color: #fff;
  --n-th-text-color: #2c3e50;
  --n-td-text-color: #4a5568;
  --n-th-font-weight: 500;
  --n-border-radius: 8px;
  --n-td-padding: 12px 16px;
  --n-th-padding: 12px 16px;
    flex: 1;
  display: flex;
  flex-direction: column;
  height: 100%;
}

.port-data-table :deep(.n-data-table-th) {
  font-size: 14px;
  letter-spacing: 0.5px;
  position: sticky;
  top: 0;
  z-index: 1;
  background-color: var(--n-th-color);
  box-shadow: 0 1px 0 0 var(--n-border-color);
}
/* 固定表头样式 */
.port-data-table :deep(.n-data-table-base-table-header) {
  position: sticky;
  top: 0;
  z-index: 2;
  background-color: var(--n-th-color);
}

/* 表格滚动区域 */
.port-data-table :deep(.n-data-table-base-table-body) {
  flex: 1;
  overflow-y: auto;
  max-height: none; /* 移除之前设置的最大高度 */
}

/* 调整滚动条样式 */
.port-data-table :deep(.n-scrollbar) {
  --n-scrollbar-color: rgba(0, 0, 0, 0.1);
  --n-scrollbar-color-hover: rgba(0, 0, 0, 0.2);
}

.port-data-table :deep(.n-scrollbar-container) {
  /* height: calc(47.06px + 100%); */
  max-height: calc(100%);
}

.port-data-table :deep(.n-data-table-td) {
  font-size: 13px;
  transition: background-color 0.2s ease;
}

.port-data-table :deep(tr:hover td) {
  background-color: #f5f7fa !important;
}

.port-data-table :deep(.n-checkbox .n-checkbox__border) {
  border-color: #d0d3d9;
}

.port-data-table :deep(.n-checkbox.n-checkbox--checked .n-checkbox__border) {
  border-color: var(--n-color-checked);
}

/* 响应式调整 */
@media (max-width: 768px) {
  .data-table-container {
    height: auto;
    max-height: 100%;
  }
  
  .port-data-table :deep(.n-data-table-base-table-body) {
    max-height: 100%;
  }
}
</style>