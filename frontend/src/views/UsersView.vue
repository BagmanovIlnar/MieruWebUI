<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useToast } from 'vue-toastification'
import {
  createUser,
  deleteUser,
  exportMitaConfig,
  exportUserClashConfig,
  fetchMitaStatus,
  fetchUser,
  fetchUsers,
  updateUser,
} from '@/api/client'
import type { MitaStatusResponse, ProxyUser, UserDetailResponse } from '@/api/types'
import QrDisplay from '@/components/QrDisplay.vue'
import UserForm from '@/components/UserForm.vue'

const toast = useToast()

const users = ref<ProxyUser[]>([])
const mitaStatus = ref<MitaStatusResponse | null>(null)
const loading = ref(true)
const showCreate = ref(false)
const editingUser = ref<ProxyUser | null>(null)
const qrUser = ref<UserDetailResponse | null>(null)
const subscriptionUrl = ref('')

function notifyMitaSync(mitaSync?: { ok: boolean; error?: string | null }) {
  if (!mitaSync) return
  if (mitaSync.ok) {
    toast.success('Пользователь сохранён, mita обновлён')
  } else {
    toast.warning(`Сохранено в БД, но mita: ${mitaSync.error ?? 'ошибка синхронизации'}`)
  }
}

async function load() {
  loading.value = true
  try {
    const [usersData, status] = await Promise.all([fetchUsers(), fetchMitaStatus()])
    users.value = usersData
    mitaStatus.value = status
  } catch {
    toast.error('Не удалось загрузить пользователей')
  } finally {
    loading.value = false
  }
}

async function onCreate(payload: { name: string; password: string; note?: string }) {
  try {
    const result = await createUser(payload)
    showCreate.value = false
    notifyMitaSync(result.mita_sync)
    await load()
  } catch (e: unknown) {
    const status = (e as { response?: { status?: number } })?.response?.status
    toast.error(status === 409 ? 'Пользователь с таким именем уже существует' : 'Ошибка создания')
  }
}

async function onUpdate(payload: { name: string; password: string; note?: string }) {
  if (!editingUser.value) return
  try {
    const result = await updateUser(editingUser.value.id, payload)
    editingUser.value = null
    notifyMitaSync(result.mita_sync)
    await load()
  } catch (e: unknown) {
    const status = (e as { response?: { status?: number } })?.response?.status
    toast.error(status === 409 ? 'Имя уже занято' : 'Ошибка обновления')
  }
}

async function onDelete(user: ProxyUser) {
  if (!confirm(`Удалить пользователя «${user.name}»?`)) return
  try {
    const result = await deleteUser(user.id)
    notifyMitaSync(result)
    await load()
  } catch {
    toast.error('Ошибка удаления')
  }
}

async function showQr(user: ProxyUser) {
  try {
    const detail = await fetchUser(user.id)
    qrUser.value = detail
    subscriptionUrl.value = detail.subscription_url
  } catch {
    toast.error('Не удалось загрузить QR')
  }
}

async function downloadMitaJson() {
  try {
    const blob = await exportMitaConfig()
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = 'mita_config.json'
    a.click()
    URL.revokeObjectURL(url)
  } catch {
    toast.error('Не удалось экспортировать JSON')
  }
}

async function downloadClashYaml(user: ProxyUser) {
  try {
    const { blob, filename } = await exportUserClashConfig(user.id)
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
  } catch {
    toast.error('Не удалось скачать YAML')
  }
}

onMounted(load)
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div>
        <h2 class="text-2xl font-semibold">Пользователи прокси</h2>
        <p v-if="mitaStatus?.last_mita_applied_at" class="mt-1 text-sm text-slate-400">
          Последняя синхронизация mita: {{ mitaStatus.last_mita_applied_at }}
        </p>
        <p v-if="mitaStatus?.last_mita_apply_status?.startsWith('error')" class="text-sm text-amber-400">
          {{ mitaStatus.last_mita_apply_status }}
        </p>
      </div>
      <div class="flex gap-2">
        <button
          class="rounded-lg border border-slate-700 px-4 py-2 text-sm hover:bg-slate-800"
          @click="downloadMitaJson"
        >
          Скачать JSON для mita
        </button>
        <button
          class="rounded-lg bg-emerald-600 px-4 py-2 text-sm hover:bg-emerald-500"
          @click="showCreate = true"
        >
          Добавить пользователя
        </button>
      </div>
    </div>

    <div v-if="loading" class="text-slate-400">Загрузка...</div>

    <div v-else class="overflow-hidden rounded-xl border border-slate-800">
      <table class="w-full text-left text-sm">
        <thead class="bg-slate-900 text-slate-400">
          <tr>
            <th class="px-4 py-3">Имя</th>
            <th class="px-4 py-3">Заметка</th>
            <th class="px-4 py-3">Создан</th>
            <th class="px-4 py-3 text-right">Действия</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="user in users" :key="user.id" class="border-t border-slate-800">
            <td class="px-4 py-3 font-medium">{{ user.name }}</td>
            <td class="px-4 py-3 text-slate-400">{{ user.note || '—' }}</td>
            <td class="px-4 py-3 text-slate-400">{{ user.created_at }}</td>
            <td class="px-4 py-3 text-right">
              <div class="flex justify-end gap-2">
                <button class="text-emerald-400 hover:underline" @click="showQr(user)">QR</button>
                <button class="hover:underline" @click="downloadClashYaml(user)">YAML</button>
                <button class="hover:underline" @click="editingUser = user">Изменить</button>
                <button class="text-red-400 hover:underline" @click="onDelete(user)">Удалить</button>
              </div>
            </td>
          </tr>
          <tr v-if="users.length === 0">
            <td class="px-4 py-8 text-center text-slate-500" colspan="4">
              Пользователей пока нет
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div
      v-if="showCreate || editingUser"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
    >
      <div class="w-full max-w-md rounded-2xl border border-slate-800 bg-slate-900 p-6">
        <h3 class="mb-4 text-lg font-semibold">
          {{ editingUser ? 'Изменить пользователя' : 'Новый пользователь' }}
        </h3>
        <UserForm
          :initial="editingUser ?? undefined"
          @cancel="showCreate = false; editingUser = null"
          @submit="editingUser ? onUpdate($event) : onCreate($event)"
        />
      </div>
    </div>

    <div
      v-if="qrUser"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
      @click.self="qrUser = null"
    >
      <div class="w-full max-w-2xl rounded-2xl border border-slate-800 bg-slate-900 p-6">
        <div class="mb-4 flex items-center justify-between">
          <h3 class="text-lg font-semibold">QR — {{ qrUser.name }}</h3>
          <button class="text-slate-400 hover:text-white" @click="qrUser = null">✕</button>
        </div>
        <div class="grid gap-8 md:grid-cols-2">
          <QrDisplay label="Подключение (mierus://)" :value="qrUser.connection_link" />
          <QrDisplay label="Подписка Clash/Mihomo (YAML)" :value="subscriptionUrl" />
        </div>
        <div class="mt-6 flex flex-wrap items-center gap-3 border-t border-slate-800 pt-4">
          <a
            :href="qrUser.clash_config_url"
            class="rounded-lg border border-slate-700 px-4 py-2 text-sm hover:bg-slate-800"
            @click.prevent="downloadClashYaml(qrUser)"
          >
            Скачать Clash YAML
          </a>
          <span class="text-xs text-slate-500">{{ qrUser.clash_config_url }}</span>
        </div>
      </div>
    </div>
  </div>
</template>
