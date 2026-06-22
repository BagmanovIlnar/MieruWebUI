<script setup lang="ts">
import QrcodeVue from 'qrcode.vue'

withDefaults(
  defineProps<{
    value: string
    label: string
    hideValue?: boolean
  }>(),
  {
    hideValue: false,
  },
)
</script>

<template>
  <div class="flex flex-col items-center gap-3">
    <p class="text-sm font-medium text-slate-300">{{ label }}</p>
    <div class="rounded-xl bg-white p-3">
      <QrcodeVue :value="value" :size="200" level="M" />
    </div>
    <p
      v-if="!hideValue"
      class="max-w-xs break-all text-center text-xs text-slate-500"
    >
      {{ value }}
    </p>
    <pre
      v-else
      class="max-h-40 w-full max-w-md overflow-auto rounded-lg border border-slate-800 bg-slate-950 p-3 text-left text-xs text-slate-400"
    >{{ value }}</pre>
  </div>
</template>
