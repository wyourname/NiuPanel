<template>
  <div class="collection-workspace webhook-workspace">
    <h1 class="sr-only">Webhook 推送</h1>
    <header class="collection-toolbar">
      <span class="text-sm font-medium text-secondary">手动发送通知</span
      ><RouterLink
        :to="{ name: 'settings', query: { section: 'notification' } }"
        class="collection-button ml-auto"
        ><span class="i-ep-setting" />通知设置</RouterLink
      >
    </header>
    <section class="collection-panel webhook-layout">
      <el-form
        class="webhook-editor"
        :model="form"
        label-position="top"
        @submit.prevent="handlePush"
      >
        <div class="webhook-fields custom-scrollbar">
          <el-form-item label="通知标题"
            ><el-input
              v-model="form.title"
              aria-label="通知标题"
              placeholder="例如：今日运行报告" /></el-form-item
          ><el-form-item label="通知级别"
            ><el-radio-group v-model="form.level" aria-label="通知级别"
              ><el-radio-button value="info">信息</el-radio-button
              ><el-radio-button value="warning">警告</el-radio-button
              ><el-radio-button value="error">错误</el-radio-button
              ><el-radio-button value="success"
                >成功</el-radio-button
              ></el-radio-group
            ></el-form-item
          ><el-form-item label="通知正文"
            ><el-input
              v-model="form.content"
              aria-label="通知正文"
              type="textarea"
              :rows="8"
              placeholder="输入需要发送的通知内容"
          /></el-form-item>
        </div>
        <footer class="webhook-submit">
          <button
            type="submit"
            class="collection-button is-primary ml-auto"
            :disabled="loading"
          >
            <span
              :class="loading ? 'i-ep-loading animate-spin' : 'i-ep-promotion'"
            />{{ loading ? "发送中…" : "发送通知" }}
          </button>
        </footer>
      </el-form>
      <aside class="webhook-reference custom-scrollbar">
        <details :open="!appStore.isMobile">
          <summary>
            API 调用示例<span class="i-ep-arrow-down" aria-hidden="true" />
          </summary>
          <p>外部脚本可使用 API 密钥调用同一个通知接口。</p>
          <pre><code>POST /api/v1/webhook/push
X-API-Key: npk_xxx

{
  "title": "运行报告",
  "content": "任务已完成",
  "level": "info"
}</code></pre>
          <p>
            在<RouterLink :to="{ name: 'settings', query: { section: 'keys' } }"
              >API 访问</RouterLink
            >中管理密钥。通知渠道和转发规则由通知设置决定。
          </p>
        </details>
      </aside>
    </section>
  </div>
</template>
<script setup lang="ts">
import { reactive, ref } from "vue";
import { ElMessage } from "element-plus";
import * as webhookApi from "@/api/webhook";
import { useHaptics } from "@/composables/useHaptics";
import { useAppStore } from "@/stores/app";

const haptics = useHaptics();
const appStore = useAppStore();
const loading = ref(false);

const form = reactive({
  title: "",
  content: "",
  level: "info",
});

const getErrorMessage = (error: unknown, fallback: string) => {
  return error instanceof Error && error.message ? error.message : fallback;
};

const handlePush = async () => {
  if (loading.value) return;
  if (!form.title.trim() || !form.content.trim()) {
    return ElMessage.warning("标题和内容均不能为空");
  }

  loading.value = true;
  haptics.impact();

  try {
    await webhookApi.pushNotification(form);
    ElMessage.success("推送指令已提交");
    // Clear form but keep level
    form.title = "";
    form.content = "";
  } catch (e: unknown) {
    ElMessage.error(getErrorMessage(e, "推送失败"));
  } finally {
    loading.value = false;
  }
};
</script>
<style scoped>
.webhook-layout {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(280px, 0.7fr);
}
.webhook-editor {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
}
.webhook-fields {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 24px;
}
.webhook-submit {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 12px;
  padding: 16px 24px;
  border-top: 1px solid var(--border-light);
}
.webhook-submit > span {
  font-size: 12px;
  color: var(--text-secondary);
}
.webhook-reference {
  min-height: 0;
  min-width: 0;
  overflow-y: auto;
  padding: 24px;
  border-left: 1px solid var(--border-light);
  background: var(--bg-subtle);
}
.webhook-reference summary {
  min-height: 32px;
  cursor: pointer;
  font-size: 14px;
  font-weight: 600;
}
.webhook-reference p {
  font-size: 13px;
  line-height: 1.8;
  color: var(--text-secondary);
}
.webhook-reference a {
  color: var(--el-color-primary);
  text-underline-offset: 3px;
}
.webhook-reference pre {
  margin: 16px 0;
  overflow-x: auto;
  font: 12px/1.8 var(--font-mono);
  color: var(--text-default);
}
@media (max-width: 768px) {
  .webhook-layout {
    display: flex;
  }
  .webhook-editor {
    flex: 1;
  }
  .webhook-fields {
    padding: 16px;
  }
  .webhook-submit {
    padding: 12px 16px;
  }
  .webhook-reference {
    flex-shrink: 0;
    max-height: 35vh;
    padding: 8px 16px;
    border-left: 0;
    border-top: 1px solid var(--border-light);
  }
  .webhook-reference summary {
    display: flex;
    align-items: center;
    min-height: 44px;
  }
  .webhook-workspace :deep(.el-radio-group) {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    width: 100%;
  }
  .webhook-workspace :deep(.el-radio-button__inner) {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 44px;
    width: 100%;
  }
}

@container collection (max-width:760px) {
  .webhook-layout {
    display: flex;
  }
  .webhook-editor {
    flex: 1;
  }
  .webhook-fields {
    padding: 16px;
  }
  .webhook-submit {
    padding: 12px 16px;
  }
  .webhook-reference {
    flex-shrink: 0;
    max-height: 35vh;
    padding: 8px 16px;
    border-left: 0;
    border-top: 1px solid var(--border-light);
  }
  .webhook-reference summary {
    display: flex;
    align-items: center;
    min-height: 44px;
  }
  .webhook-workspace :deep(.el-radio-group) {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    width: 100%;
  }
  .webhook-workspace :deep(.el-radio-button__inner) {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 44px;
    width: 100%;
  }
}
.webhook-reference summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  list-style: none;
}
.webhook-reference summary::-webkit-details-marker {
  display: none;
}
.webhook-reference details[open] summary > span {
  transform: rotate(180deg);
}
</style>
