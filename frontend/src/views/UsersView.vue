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
const detailUser = ref<UserDetailResponse | null>(null)
const detailLoading = ref(false)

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
    if (detailUser.value?.id === user.id) {
      detailUser.value = null
    }
    await load()
  } catch {
    toast.error('Ошибка удаления')
  }
}

async function openUserInfo(user: ProxyUser) {
  detailLoading.value = true
  detailUser.value = null
  try {
    detailUser.value = await fetchUser(user.id)
  } catch {
    toast.error('Не удалось загрузить информацию')
  } finally {
    detailLoading.value = false
  }
}

function closeUserInfo() {
  detailUser.value = null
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

async function downloadClashYaml(user: Pick<ProxyUser, 'id'>) {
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
            <th class="px-4 py-3 text-center">Информация</th>
            <th class="px-4 py-3 text-right">Действия</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="user in users" :key="user.id" class="border-t border-slate-800">
            <td class="px-4 py-3 font-medium">{{ user.name }}</td>
            <td class="px-4 py-3 text-slate-400">{{ user.note || '—' }}</td>
            <td class="px-4 py-3 text-slate-400">{{ user.created_at }}</td>
            <td class="px-4 py-3 text-center">
              <button
                type="button"
                class="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-slate-700 text-slate-300 transition hover:border-emerald-600 hover:bg-slate-800 hover:text-emerald-400"
                title="Информация и QR-коды"
                @click="openUserInfo(user)"
              >
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" class="h-4 w-4" aria-hidden="true">
                  <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2" />
                  <path stroke="currentColor" stroke-linecap="round" stroke-width="2" d="M12 11v5" />
                  <circle cx="12" cy="8" r="1" fill="currentColor" />
                </svg>
                <span class="sr-only">Информация</span>
              </button>
            </td>
            <td class="px-4 py-3 text-right">
              <div class="flex justify-end gap-2">
                <button class="hover:underline" @click="editingUser = user">Изменить</button>
                <button class="text-red-400 hover:underline" @click="onDelete(user)">Удалить</button>
              </div>
            </td>
          </tr>
          <tr v-if="users.length === 0">
            <td class="px-4 py-8 text-center text-slate-500" colspan="5">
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
      v-if="detailLoading || detailUser"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
      @click.self="closeUserInfo"
    >
      <div
        class="flex max-h-[90vh] w-full max-w-3xl flex-col overflow-hidden rounded-2xl border border-slate-800 bg-slate-900"
      >
        <div class="flex shrink-0 items-center justify-between gap-4 border-b border-slate-800 px-6 py-4">
          <h3 class="text-lg font-semibold">
            {{ detailUser ? detailUser.name : 'Загрузка...' }}
          </h3>
          <button
            type="button"
            class="text-slate-400 hover:text-white"
            aria-label="Закрыть"
            @click="closeUserInfo"
          >
            ✕
          </button>
        </div>

        <div class="min-h-0 flex-1 overflow-y-auto px-6 py-4">
          <div v-if="detailLoading" class="py-12 text-center text-slate-400">Загрузка...</div>

          <template v-else-if="detailUser">
            <dl class="mb-6 grid gap-3 rounded-xl border border-slate-800 bg-slate-950/50 p-4 text-sm sm:grid-cols-2">
            <div>
              <dt class="text-slate-500">Логин</dt>
              <dd class="mt-1 font-medium">{{ detailUser.name }}</dd>
            </div>
            <div>
              <dt class="text-slate-500">Пароль</dt>
              <dd class="mt-1 break-all font-mono text-slate-200">{{ detailUser.password }}</dd>
            </div>
            <div>
              <dt class="text-slate-500">Заметка</dt>
              <dd class="mt-1">{{ detailUser.note || '—' }}</dd>
            </div>
            <div>
              <dt class="text-slate-500">ID</dt>
              <dd class="mt-1 break-all font-mono text-xs text-slate-400">{{ detailUser.id }}</dd>
            </div>
            <div>
              <dt class="text-slate-500">Создан</dt>
              <dd class="mt-1">{{ detailUser.created_at }}</dd>
            </div>
            <div>
              <dt class="text-slate-500">Обновлён</dt>
              <dd class="mt-1">{{ detailUser.updated_at }}</dd>
            </div>
          </dl>

          <h4 class="mb-4 text-sm font-medium text-slate-300">QR-коды и ссылки</h4>

          <div class="grid gap-8">
            <QrDisplay
              v-if="detailUser.clash_config_yaml"
              label="Karing (Clash YAML)"
              :value="detailUser.clash_config_yaml"
              hide-value
            />
            <div v-if="detailUser.sn_connection_link || detailUser.connection_link" class="grid gap-6 md:grid-cols-2">
              <QrDisplay
                v-if="detailUser.sn_connection_link"
                label="NekoBox (sn://)"
                :value="detailUser.sn_connection_link"
              />
              <QrDisplay
                v-if="detailUser.connection_link"
                label="Exclave (mierus://)"
                :value="detailUser.connection_link"
              />
            </div>
            <QrDisplay
              label="Подписка (все пользователи)"
              :value="detailUser.subscription_url"
            />
          </div>

          <p
            v-if="!detailUser.clash_config_yaml"
            class="mt-4 rounded-lg border border-amber-800/50 bg-amber-950/30 px-4 py-3 text-sm text-amber-300"
          >
            Сначала укажите адрес сервера и порты в разделе «Настройки».
          </p>

          <div class="mt-6 space-y-2 border-t border-slate-800 pt-4 text-xs text-slate-500">
            <p v-if="detailUser.clash_config_yaml" class="whitespace-pre-wrap break-all font-mono">
              <span class="block text-slate-400">Clash YAML:</span>
              {{ detailUser.clash_config_yaml }}
            </p>
            <p v-if="detailUser.sn_connection_link" class="break-all">
              <span class="text-slate-400">sn://</span> {{ detailUser.sn_connection_link }}
            </p>
            <p v-if="detailUser.connection_link" class="break-all">
              <span class="text-slate-400">mierus://</span> {{ detailUser.connection_link }}
            </p>
            <p class="break-all">
              <span class="text-slate-400">Подписка:</span> {{ detailUser.subscription_url }}
            </p>
            <p class="break-all">
              <span class="text-slate-400">YAML:</span> {{ detailUser.clash_config_url }}
            </p>
          </div>

          <div class="mt-6 flex flex-wrap gap-3 border-t border-slate-800 pt-4">
            <button
              type="button"
              class="rounded-lg border border-slate-700 px-4 py-2 text-sm hover:bg-slate-800"
              @click="downloadClashYaml(detailUser)"
            >
              Скачать Clash YAML
            </button>
          </div>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>
