<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useToast } from 'vue-toastification'
import { login } from '@/api/client'

const router = useRouter()
const toast = useToast()

const username = ref('admin')
const password = ref('changeme')
const loading = ref(false)

async function onSubmit() {
  loading.value = true
  try {
    await login(username.value, password.value)
    toast.success('Вход выполнен')
    router.push('/users')
  } catch {
    toast.error('Неверный логин или пароль')
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="mx-auto max-w-md pt-16">
    <div class="rounded-2xl border border-slate-800 bg-slate-900 p-8 shadow-xl">
      <h2 class="mb-2 text-2xl font-semibold">Вход в панель</h2>
      <p class="mb-6 text-sm text-slate-400">Управление пользователями mieru / mita</p>

      <form class="space-y-4" @submit.prevent="onSubmit">
        <div>
          <label class="mb-1 block text-sm text-slate-300">Логин</label>
          <input
            v-model="username"
            class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2"
            required
          />
        </div>
        <div>
          <label class="mb-1 block text-sm text-slate-300">Пароль</label>
          <input
            v-model="password"
            type="password"
            class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2"
            required
          />
        </div>
        <button
          :disabled="loading"
          class="w-full rounded-lg bg-emerald-600 px-4 py-2 font-medium hover:bg-emerald-500 disabled:opacity-50"
          type="submit"
        >
          {{ loading ? 'Вход...' : 'Войти' }}
        </button>
      </form>
    </div>
  </div>
</template>
