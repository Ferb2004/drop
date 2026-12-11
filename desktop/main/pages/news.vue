<template>
  <div class="p-8 overflow-y-auto h-full">
    <h1 class="text-2xl font-bold font-display text-zinc-100 mb-6">News</h1>

    <p v-if="loading" class="text-zinc-400">Loading…</p>
    <p v-else-if="error" class="text-red-400">{{ error }}</p>
    <p v-else-if="articles.length === 0" class="text-zinc-400">No news yet.</p>

    <div v-else class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
      <article
        v-for="a in articles"
        :key="a.id"
        class="rounded-lg bg-zinc-800/50 overflow-hidden"
      >
        <img
          v-if="a.imageObjectId"
          :src="useObject(a.imageObjectId)"
          class="h-40 w-full object-cover"
          alt=""
        />
        <div class="p-4">
          <h2 class="text-lg font-semibold text-zinc-100">{{ a.title }}</h2>
          <p class="mt-1 text-sm text-zinc-400">{{ a.description }}</p>
          <p class="mt-3 text-xs text-zinc-500">
            {{ new Date(a.publishedAt).toLocaleDateString() }}
          </p>
        </div>
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import type { NewsArticle } from "~/types";

const articles = ref<NewsArticle[]>([]);
const loading = ref(true);
const error = ref<string | null>(null);

onMounted(async () => {
  try {
    articles.value = await invoke<NewsArticle[]>("fetch_news", {
      limit: 20,
      skip: 0,
    });
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
});
</script>
