<script setup lang="ts">
import QrcodeVue from 'qrcode.vue'

defineProps<{
  value: string
  label: string
}>()
</script>

<template>
  <div class="flex flex-col items-center gap-3">
    <p class="text-sm font-medium text-slate-300">{{ label }}</p>
    <div class="rounded-xl bg-white p-3">
      <QrcodeVue :value="value" :size="180" level="M" />
    </div>
    <p class="max-w-xs break-all text-center text-xs text-slate-500">{{ value }}</p>
  </div>
</template>
