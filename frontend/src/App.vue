<script setup lang="ts">
import { RouterLink, RouterView, useRoute } from 'vue-router'
import SnowEffect from './components/SnowEffect.vue'
import NoticeToast from './components/NoticeToast.vue'
import { useConnection } from './composables/useConnection'
import { loadEffectsConfig } from './composables/useEffectsConfig'

// サーバーとの接続を 10 秒ごとに確認し、切れていたらナビゲーションバーに表示する
const { isConnected } = useConnection()
// 演出の速さ (config.toml の [effects]) を読み込む
loadEffectsConfig()
const route = useRoute()
</script>

<template>
  <div class="app-container">
    <SnowEffect />
    <nav v-if="!route.meta.hideNav" class="nav-bar">
      <RouterLink to="/" class="nav-link">Bingo</RouterLink>
      <RouterLink to="/amida" class="nav-link">Amidakuji</RouterLink>
      <span v-if="!isConnected" class="connection-lost" title="backend.exe が起動しているか確認してください">● 未接続</span>
    </nav>
    <NoticeToast />

    <main class="main-content">
      <RouterView />
    </main>
  </div>
</template>

<style>
/*
 * 色の定義 (テーマ)
 * 見た目の色はここでまとめて調整する。各コンポーネントは var(--color-...) で参照する
 */
:root {
  /* 背景のグラデーション (明るめのクリスマスグリーン) */
  --color-bg-start: #2a8c55;
  --color-bg-end: #4aa86a;
  /* 金色 (見出し・ボタン・ラベル) */
  --color-gold: #f5c542;
  --color-gold-rgb: 245, 197, 66;
  /* 赤 (ビンゴの数字・枠、エラー) */
  --color-red: #e8344e;
  --color-red-rgb: 232, 52, 78;
  /* 金色の上に置く文字の色 (濃い緑) */
  --color-on-gold: #155a32;
  /* パネル (履歴・設定パネル・入力欄の行など): 明るいすりガラス風 */
  --color-panel: rgba(255, 255, 255, 0.18);
  --color-panel-border: rgba(255, 255, 255, 0.3);
  /* 文字を多く載せるパネル (あみだくじの設定画面など): 少し濃い緑 */
  --color-panel-strong: rgba(14, 70, 40, 0.55);
  --color-panel-strong-hover: rgba(14, 70, 40, 0.75);
  /* あみだくじのボードの背景 (白い線がはっきり見えるように濃いめ) */
  --color-board: rgba(14, 70, 40, 0.8);
  /* ナビゲーションバー */
  --color-nav: rgba(255, 255, 255, 0.15);

  /* フォント (英数字は同梱のフォント、日本語は端末に入っているゴシック体) */
  --font-body: 'Montserrat', 'Hiragino Sans', 'Hiragino Kaku Gothic ProN', 'Yu Gothic UI', 'Yu Gothic', Meiryo, sans-serif;
  /* 英語の見出し (Christmas Bingo / Amidakuji) */
  --font-title: 'Cinzel', 'Times New Roman', serif;
}

/*
 * 見出しの飾り: 両側に金色の細い線を引く (絵文字の代わり)
 */
.deco-title {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.6em;
}

.deco-title::before,
.deco-title::after {
  content: '';
  flex: none;
  width: 2.2em;
  height: 2px;
  border-radius: 1px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
}

.deco-title::before {
  background: linear-gradient(to right, rgba(var(--color-gold-rgb), 0), var(--color-gold));
}

.deco-title::after {
  background: linear-gradient(to left, rgba(var(--color-gold-rgb), 0), var(--color-gold));
}

/* グローバルスタイル */
body {
  margin: 0;
  background: linear-gradient(135deg, var(--color-bg-start), var(--color-bg-end));
  color: white;
  font-family: var(--font-body);
  font-weight: 500;
  overflow: hidden;
}

/* ボタンや入力欄は、そのままだとブラウザ標準のフォント (Arial など) になるので、本文と揃える */
button,
input,
select,
textarea {
  font-family: inherit;
}
</style>

<style scoped>
.app-container {
  display: flex;
  flex-direction: column;
  height: 100vh;
}

.nav-bar {
  position: relative;
  display: flex;
  justify-content: center;
  gap: 20px;
  padding: 10px;
  background-color: var(--color-nav);
  z-index: 10;
}

.nav-link {
  color: rgba(255, 255, 255, 0.7);
  text-decoration: none;
  font-size: 1.2rem;
  font-weight: bold;
  padding: 5px 10px;
  border-radius: 5px;
  transition: all 0.3s ease;
}

.nav-link:hover, .nav-link.router-link-active {
  color: var(--color-gold);
  background-color: rgba(255, 255, 255, 0.1);
}

.connection-lost {
  position: absolute;
  right: 20px;
  align-self: center;
  color: #ff6b81;
  font-weight: bold;
  font-size: 1.1rem;
}

.main-content {
  flex: 1;
  position: relative;
  overflow: hidden;
}
</style>
