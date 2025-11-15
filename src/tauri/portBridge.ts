import { invoke } from '@tauri-apps/api/core';

import type { PortInfo } from '@/types/port'

export async function getPortList(): Promise<PortInfo[]> {
  return await invoke<PortInfo[]>('list_ports')
}

export async function releasePort(pid?: number): Promise<void> {
  if (!pid) {
    throw new Error('无效的进程ID')
  }
  return await invoke<void>('release_port', { pid })
}