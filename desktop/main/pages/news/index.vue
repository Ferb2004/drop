<template>
  <iframe :src="convertedNewsUrl" class="grow w-full h-full" />
</template>
<script setup lang="ts">
import { convertFileSrc } from "@tauri-apps/api/core";

const route = useRoute();

const newsId = route.query.newsId?.toString();

// This is necessary because convertFileSrc encodes the URI
const convertedNewsUrl = convertFileSrc(`dummyvalue`, "server").replace(
  "dummyvalue",
  newsId ? `news/${newsId}` : "news",
);
</script>
