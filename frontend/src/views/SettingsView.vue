<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { useToast } from 'vue-toastification'
import { fetchSettings, updateSettings } from '@/api/client'
import type { PortBinding } from '@/api/types'

const toast = useToast()
const loading = ref(true)
const saving = ref(false)

const form = reactive({
  server_address: '',
  profile_name: 'default',
  mtu: 1400,
  multiplexing: 'MULTIPLEXING_LOW',
  handshake_mode: 'HANDSHAKE_STANDARD',
  logging_level: 'INFO',
  port_bindings: [] as PortBinding[],
})

function addPort() {
  form.port_bindings.push({ port: 2027, protocol: 'TCP' })
}

function removePort(index: number) {
  form.port_bindings.splice(index, 1)
}

function normalizeBinding(binding: PortBinding): PortBinding {
  const portRange = binding.portRange?.trim()
  if (portRange) {
    return { protocol: binding.protocol || 'TCP', portRange }
  }
  return {
    protocol: binding.protocol || 'TCP',
    port: binding.port,
  }
}

function normalizeBindings(bindings: PortBinding[]) {
  return bindings.map(normalizeBinding).filter((binding) => binding.port || binding.portRange)
}

async function load() {
  loading.value = true
  try {
    const settings = await fetchSettings()
    form.server_address = settings.server_address
    form.profile_name = settings.profile_name
    form.mtu = settings.mtu
    form.multiplexing = settings.multiplexing
    form.handshake_mode = settings.handshake_mode
    form.logging_level = settings.logging_level
    form.port_bindings = settings.port_bindings.length
      ? normalizeBindings(settings.port_bindings)
      : [{ port: 2027, protocol: 'TCP' }]
  } catch {
    toast.error('Не удалось загрузить настройки')
  } finally {
    loading.value = false
  }
}

async function onSave() {
  saving.value = true
  try {
    const result = await updateSettings({
      server_address: form.server_address,
      profile_name: form.profile_name,
      port_bindings: normalizeBindings(form.port_bindings),
      mtu: form.mtu,
      multiplexing: form.multiplexing,
      handshake_mode: form.handshake_mode,
      logging_level: form.logging_level,
    })
    if (result.mita_sync?.ok) {
      toast.success('Настройки сохранены, mita обновлён')
    } else if (result.mita_sync) {
      toast.warning(`Сохранено, но mita: ${result.mita_sync.error}`)
    } else {
      toast.success('Настройки сохранены')
    }
  } catch {
    toast.error('Ошибка сохранения')
  } finally {
    saving.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="max-w-2xl space-y-6">
    <div>
      <h2 class="text-2xl font-semibold">Настройки сервера</h2>
      <p class="mt-1 text-sm text-slate-400">
        Используются для QR-кодов и синхронизации с mita
      </p>
    </div>

    <div v-if="loading" class="text-slate-400">Загрузка...</div>

    <form v-else class="space-y-5 rounded-xl border border-slate-800 bg-slate-900 p-6" @submit.prevent="onSave">
      <div>
        <label class="mb-1 block text-sm text-slate-300">Адрес сервера (IP или домен)</label>
        <input
          v-model="form.server_address"
          class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2"
          placeholder="1.2.3.4"
          required
        />
      </div>

      <div class="grid gap-4 md:grid-cols-2">
        <div>
          <label class="mb-1 block text-sm text-slate-300">Profile</label>
          <input v-model="form.profile_name" class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2" />
        </div>
        <div>
          <label class="mb-1 block text-sm text-slate-300">MTU</label>
          <input v-model.number="form.mtu" type="number" class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2" />
        </div>
      </div>

      <div class="grid gap-4 md:grid-cols-2">
        <div>
          <label class="mb-1 block text-sm text-slate-300">Multiplexing</label>
          <select v-model="form.multiplexing" class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2">
            <option value="MULTIPLEXING_OFF">OFF</option>
            <option value="MULTIPLEXING_LOW">LOW</option>
            <option value="MULTIPLEXING_MIDDLE">MIDDLE</option>
            <option value="MULTIPLEXING_HIGH">HIGH</option>
          </select>
        </div>
        <div>
          <label class="mb-1 block text-sm text-slate-300">Handshake mode</label>
          <select v-model="form.handshake_mode" class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2">
            <option value="HANDSHAKE_STANDARD">STANDARD</option>
            <option value="HANDSHAKE_NO_WAIT">NO_WAIT</option>
          </select>
        </div>
      </div>

      <div>
        <label class="mb-1 block text-sm text-slate-300">Logging level</label>
        <select v-model="form.logging_level" class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2">
          <option value="DEBUG">DEBUG</option>
          <option value="INFO">INFO</option>
          <option value="WARN">WARN</option>
          <option value="ERROR">ERROR</option>
        </select>
      </div>

      <div>
        <div class="mb-2 flex items-center justify-between">
          <label class="text-sm text-slate-300">Порты</label>
          <button class="text-sm text-emerald-400 hover:underline" type="button" @click="addPort">
            + Добавить порт
          </button>
        </div>
        <div class="space-y-2">
          <div
            v-for="(binding, index) in form.port_bindings"
            :key="index"
            class="flex flex-wrap items-center gap-2 rounded-lg border border-slate-800 p-3"
          >
            <input
              v-model.number="binding.port"
              type="number"
              placeholder="Порт"
              class="w-28 rounded-lg border border-slate-700 bg-slate-950 px-2 py-1"
            />
            <input
              v-model="binding.portRange"
              placeholder="Диапазон (2012-2022)"
              class="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-2 py-1"
            />
            <select v-model="binding.protocol" class="rounded-lg border border-slate-700 bg-slate-950 px-2 py-1">
              <option value="TCP">TCP</option>
              <option value="UDP">UDP</option>
            </select>
            <button class="text-red-400 hover:underline" type="button" @click="removePort(index)">
              Удалить
            </button>
          </div>
        </div>
      </div>

      <button
        :disabled="saving"
        class="rounded-lg bg-emerald-600 px-4 py-2 hover:bg-emerald-500 disabled:opacity-50"
        type="submit"
      >
        {{ saving ? 'Сохранение...' : 'Сохранить' }}
      </button>
    </form>
  </div>
</template>
