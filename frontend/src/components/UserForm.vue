<script setup lang="ts">
import { reactive, ref } from 'vue'

const props = defineProps<{
  initial?: {
    name: string
    password: string
    note?: string | null
  }
  submitLabel?: string
}>()

const emit = defineEmits<{
  submit: [payload: { name: string; password: string; note?: string }]
  cancel: []
}>()

const form = reactive({
  name: props.initial?.name ?? '',
  password: props.initial?.password ?? '',
  note: props.initial?.note ?? '',
})

const loading = ref(false)

function onSubmit() {
  emit('submit', {
    name: form.name.trim(),
    password: form.password,
    note: form.note.trim() || undefined,
  })
}
</script>

<template>
  <form class="space-y-4" @submit.prevent="onSubmit">
    <div>
      <label class="mb-1 block text-sm text-slate-300">Имя пользователя</label>
      <input
        v-model="form.name"
        class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2"
        required
      />
    </div>
    <div>
      <label class="mb-1 block text-sm text-slate-300">Пароль</label>
      <input
        v-model="form.password"
        type="text"
        class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2"
        required
      />
    </div>
    <div>
      <label class="mb-1 block text-sm text-slate-300">Заметка</label>
      <input
        v-model="form.note"
        class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2"
      />
    </div>
    <div class="flex gap-3">
      <button
        class="rounded-lg bg-emerald-600 px-4 py-2 hover:bg-emerald-500"
        type="submit"
      >
        {{ submitLabel ?? 'Сохранить' }}
      </button>
      <button
        class="rounded-lg border border-slate-700 px-4 py-2 hover:bg-slate-800"
        type="button"
        @click="emit('cancel')"
      >
        Отмена
      </button>
    </div>
  </form>
</template>
