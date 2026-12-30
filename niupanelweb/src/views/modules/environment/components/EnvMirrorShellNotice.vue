<template>
  <div
    class="flex flex-col items-center justify-center gap-4 py-8 text-center"
  >
    <div
      class="flex h-14 w-14 items-center justify-center rounded-md bg-orange-500/10"
    >
      <div class="i-ep-warning text-3xl text-orange-500"></div>
    </div>
    <div>
      <div class="text-sm font-semibold text-default mb-1.5">
        Linux 软件源需在容器内配置
      </div>
      <div class="text-xs text-secondary leading-relaxed max-w-xs">
        请直接修改 <code class="bg-subtle px-1.5 py-0.5 rounded font-mono">/etc/apt/sources.list</code> 或
        <code class="bg-subtle px-1.5 py-0.5 rounded font-mono">/etc/apt/sources.list.d/*.sources</code>。
      </div>
    </div>
    <el-button @click="emit('close')">关闭</el-button>
  </div>
</template>

<script setup lang="ts">
const emit = defineEmits<{
  (event: "close"): void;
}>();
</script>
