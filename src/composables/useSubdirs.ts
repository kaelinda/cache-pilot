import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { SubDir } from '@/types/scan'

const CACHE_TTL = 10 * 1000 // 10秒缓存

const cache = new Map<string, { data: SubDir[]; timestamp: number }>()

export function useSubdirs() {
  const loading = ref(false)
  const error = ref<string | null>(null)

  async function getSubdirs(ruleId: string, path: string): Promise<SubDir[]> {
    // 检查缓存
    const cached = cache.get(ruleId)
    if (cached && Date.now() - cached.timestamp < CACHE_TTL) {
      return cached.data
    }

    loading.value = true
    error.value = null

    try {
      const subdirs = await invoke<SubDir[]>('scan_subdirs', { path })
      cache.set(ruleId, { data: subdirs, timestamp: Date.now() })
      return subdirs
    } catch (e) {
      error.value = String(e)
      return []
    } finally {
      loading.value = false
    }
  }

  return { loading, error, getSubdirs }
}
