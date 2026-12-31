import { ref } from "vue";
import * as shareApi from "@/api/share";
import type { MarketScriptAggregated } from "@/types";

export function useShareMarket() {
  const marketScripts = ref<MarketScriptAggregated[]>([]);
  const loadingMarket = ref(false);
  const marketError = ref("");

  const fetchMarketScripts = async () => {
    loadingMarket.value = true;
    marketError.value = "";
    try {
      const res = await shareApi.listMarketScripts();
      marketScripts.value = res.data;
    } catch {
      marketError.value = "分享资源未能加载，请检查连接或订阅源后重试。";
    } finally {
      loadingMarket.value = false;
    }
  };

  return {
    fetchMarketScripts,
    loadingMarket,
    marketScripts,
    marketError,
  };
}
