<script setup lang="ts">
import { fetchMitaInfo } from '@/api/client'
import type { MitaInfoResponse } from '@/api/types'
import { onMounted, onUnmounted, ref } from 'vue'

const info = ref<MitaInfoResponse | null>(null)
const loading = ref(true)

let timer: ReturnType<typeof setInterval> | undefined

async function load() {
  try {
    info.value = await fetchMitaInfo()
  } catch {
    info.value = {
      installed: false,
      version: null,
      bin_path: 'mita',
      error: 'не удалось проверить mita',
    }
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  load()
  timer = setInterval(load, 30_000)
})

onUnmounted(() => {
  if (timer) clearInterval(timer)
})
</script>

<template>
  <footer
    class="fixed inset-x-0 bottom-0 z-20 border-t border-slate-800 bg-slate-900/95 backdrop-blur"
  >
    <div class="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-2 text-sm">
      <span class="text-slate-400">mita</span>

      <div v-if="loading" class="text-slate-500">Проверка...</div>

      <div
        v-else-if="info?.installed"
        class="flex items-center gap-2 text-emerald-400"
      >
        <span class="inline-block h-2 w-2 rounded-full bg-emerald-400" />
        <span>Установлена</span>
        <span v-if="info.version" class="font-mono text-slate-300">v{{ info.version }}</span>
        <span class="hidden text-slate-500 sm:inline">({{ info.bin_path }})</span>
      </div>

      <div
        v-else
        class="flex items-center gap-2 text-red-400"
      >
        <span class="inline-block h-2 w-2 rounded-full bg-red-500" />
        <span class="font-medium">Не установлена</span>
        <span v-if="info?.error" class="hidden text-red-300/80 sm:inline">— {{ info.error }}</span>
      </div>
    </div>
  </footer>
</template>
