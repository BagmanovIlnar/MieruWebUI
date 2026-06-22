<script setup lang="ts">
import { RouterLink, RouterView } from 'vue-router'
import { clearToken, isAuthenticated } from '@/api/client'
import MitaStatusBar from '@/components/MitaStatusBar.vue'
import { useRouter } from 'vue-router'

const router = useRouter()

function logout() {
  clearToken()
  router.push('/login')
}
</script>

<template>
  <div class="min-h-screen">
    <header
      v-if="isAuthenticated"
      class="border-b border-slate-800 bg-slate-900/80 backdrop-blur sticky top-0 z-10"
    >
      <div class="mx-auto flex max-w-6xl items-center justify-between px-4 py-4">
        <div class="flex items-center gap-6">
          <h1 class="text-lg font-semibold text-emerald-400">MieruWebUI</h1>
          <nav class="flex gap-4 text-sm">
            <RouterLink class="hover:text-emerald-300" to="/users">Пользователи</RouterLink>
            <RouterLink class="hover:text-emerald-300" to="/settings">Настройки</RouterLink>
          </nav>
        </div>
        <button
          class="rounded-lg border border-slate-700 px-3 py-1.5 text-sm hover:bg-slate-800"
          @click="logout"
        >
          Выйти
        </button>
      </div>
    </header>
    <main class="mx-auto max-w-6xl px-4 py-8" :class="{ 'pb-20': isAuthenticated }">
      <RouterView />
    </main>
    <MitaStatusBar v-if="isAuthenticated" />
  </div>
</template>
