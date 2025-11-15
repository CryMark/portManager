<template>
  <div class="port-settings-container">
    <n-h2 class="page-title">端口设置</n-h2>
    
    <n-card class="settings-card" :bordered="false">
      <n-h3 class="section-title">动态端口范围设置</n-h3>
      <n-p class="section-description">
        动态端口范围用于临时连接。Windows默认范围是49152-65535
      </n-p>
      
      <div class="port-range-form">
        <div class="form-row">
          <n-form-item label="当前端口范围：" class="current-range">
            <n-text v-if="currentRange" strong>
              {{ currentRange[0] }} - {{ currentRange[1] }}
            </n-text>
            <n-skeleton v-else width="120px" height="24px" />
          </n-form-item>
        </div>
        
        <div class="form-row">
          <n-form-item label="起始端口：" path="startPort">
            <n-input-number
              v-model:value="startPort"
              :min="1024"
              :max="65535"
              :step="1"
              :disabled="loading"
              placeholder="请输入起始端口"
              clearable
              class="port-input"
            />
          </n-form-item>
          
          <n-form-item label="结束端口：" path="endPort">
            <n-input-number
              v-model:value="endPort"
              :min="1024"
              :max="65535"
              :step="1"
              :disabled="loading"
              placeholder="请输入结束端口"
              clearable
              class="port-input"
            />
          </n-form-item>
        </div>
        
        <div class="form-actions">
          <n-button
            type="primary"
            @click="handleGetCurrentRange"
            :loading="loading"
            class="action-btn"
            round
            ghost
          >
            <template #icon>
              <n-icon><RefreshIcon /></n-icon>
            </template>
            获取当前范围
          </n-button>
          
          <n-button
            type="info"
            @click="handleSetRange"
            :loading="settingLoading"
            :disabled="!isFormValid"
            class="action-btn"
            round
          >
            <template #icon>
              <n-icon><SaveIcon /></n-icon>
            </template>
            保存设置
          </n-button>
        </div>
      </div>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { 
  NH2, 
  NH3, 
  NText, 
  NP, 
  NFormItem, 
  NInputNumber, 
  NButton, 
  NIcon, 
  NCard,
  NSkeleton,
  useMessage
} from 'naive-ui'
import { Refresh as RefreshIcon, Save as SaveIcon } from '@vicons/ionicons5'
import { invoke } from '@tauri-apps/api/core'

const message = useMessage()

const currentRange = ref<[number, number] | null>(null)
const startPort = ref<number | null>(null)
const endPort = ref<number | null>(null)
const loading = ref(false)
const settingLoading = ref(false)

const isFormValid = computed(() => {
  return startPort.value !== null && 
         endPort.value !== null && 
         startPort.value < endPort.value &&
         startPort.value >= 1024 && 
         endPort.value <= 65535
})

onMounted(() => {
  handleGetCurrentRange()
})

const handleGetCurrentRange = async () => {
  try {
    loading.value = true
    const range = await invoke<[number, number]>('get_dynamic_port_range')
    currentRange.value = range
    startPort.value = range[0]
    endPort.value = range[1]
    message.success('获取当前端口范围成功')
  } catch (error) {
    message.error(`获取端口范围失败: ${error}`)
  } finally {
    loading.value = false
  }
}

const handleSetRange = async () => {
  if (!isFormValid.value) return
  
  try {
    settingLoading.value = true
    await invoke('set_dynamic_port_range', { 
      startPort: startPort.value, 
      endPort: endPort.value 
    })
    message.success('端口范围设置成功，重启Winnet服务后生效', {
      duration: 5000
    })
    await handleGetCurrentRange()
  } catch (error) {
    message.error(`设置端口范围失败: ${error}`)
  } finally {
    settingLoading.value = false
  }
}
</script>

<style scoped>
.port-settings-container {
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

.settings-card {
  border-radius: 12px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.03);
  background-color: #fff;
  padding: 24px;
  border: 1px solid #e1e3e7;
}

.section-title {
  color: #2c3e50;
  font-weight: 500;
  margin-top: 0;
  margin-bottom: 12px;
  font-size: 18px;
}

.section-description {
  color: #666;
  margin-top: 0;
  margin-bottom: 24px;
  font-size: 14px;
}

.port-range-form {
  max-width: 800px;
}

.form-row {
  display: flex;
  gap: 24px;
  margin-bottom: 20px;
  align-items: flex-start;
}

.form-row .n-form-item {
  flex: 1;
}

.current-range {
  margin-bottom: 16px;
}

.port-input {
  width: 100%;
}

.form-actions {
  display: flex;
  gap: 16px;
  margin-top: 32px;
}

.action-btn {
  min-width: 140px;
  transition: all 0.3s ease;
}

.action-btn:hover {
  transform: translateY(-1px);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}
</style>