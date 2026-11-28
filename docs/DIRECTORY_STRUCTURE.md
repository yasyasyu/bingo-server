# ディレクトリ構造とファイル解説

プロジェクトの主要なディレクトリとファイルの役割について解説します。

## 📂 プロジェクトルート (`/`)

| パス | 説明 |
| :--- | :--- |
| `backend/` | RustによるAPIサーバーのソースコード |
| `frontend/` | Vue.jsによるフロントエンドアプリケーションのソースコード |
| `docs/` | 設計書、仕様書などのドキュメント群 |
| `.github/workflows/ci.yml` | CI。push / PR ごとに fmt・clippy・テスト・ビルドを実行し、タグ (`v*`) では release フォルダを作る |
| `scripts/allow-firewall.cmd` / `.ps1` | スマホなど同じネットワークの端末から接続できるよう、ファイアウォールでポートを許可する（release にもコピーされる） |
| `scripts/build-release.ps1` | 当日用の `release/` フォルダ（exe + dist）を作るスクリプト |
| `release/` | ビルド結果（Git管理外） |
| `README.md` | プロジェクトの概要とセットアップ手順 |

## 📂 バックエンド (`backend/`)

Rust (Axum) で実装されたREST APIサーバーです。

| パス | 説明 |
| :--- | :--- |
| `Cargo.toml` | 依存関係の定義ファイル (package.jsonのようなもの) |
| `src/main.rs` | **エントリーポイント**。設定・シードの読み込み、`dist` の検出、サーバーの起動を行います。 |
| `src/persistence.rs` | **状態の保存**。ビンゴ・あみだくじの状態を `data/*.json` に保存・復元します。 |
| `src/config.rs` | **設定**。`config.toml` の読み込み、値の範囲チェック、シードの計算を行います。 |
| `src/lib.rs` | **ルーティング**。`/api` の API と、`dist` の静的ファイル配信を組み立てます（`build_router`, `build_app`）。 |
| `src/error.rs` | **エラー**。API のエラー (`ApiError`) を `{ "error": ... }` とステータスコードに変換します。 |
| `tests/api.rs` | API 全体のテスト（`Router` に直接リクエストを送る）。 |
| `src/domain.rs` | **ドメイン層**。`BingoGame`, `AmidaGame` 構造体など、純粋なビジネスロジック（抽選、リセット）を記述しています。Webフレームワークには依存しません。 |
| `src/state.rs` | **状態管理**。アプリケーション全体で共有する状態 (`AppState`) を定義し、スレッドセーフに管理します。 |
| `src/handlers.rs` | **インターフェース層**。HTTPリクエストを受け取り、ドメインロジックを実行してJSONレスポンスを返します。 |
| `src/rng.rs` | **乱数生成**。乱数生成トレイト (`IRng`) と Mersenne Twister (MT19937) の実装。配列での初期化 (`init_by_array`) に対応。 |
| `src/seed.rs` | **シード**。`seeds.txt` の数を SHA-256 にかけて、256 ビットのシードを作ります。 |
| `config.example.toml` | 設定ファイルのサンプル。`config.toml` にコピーして使います。 |
| `config.toml` | 設定ファイル（Git管理外）。 |
| `seeds.txt` | 乱数シード設定ファイル（Git管理外）。 |
| `data/` | 状態の保存先（Git管理外。起動時に自動で作られる）。 |

## 📂 フロントエンド (`frontend/`)

Vue.js + TypeScript (Vite) で実装されたSPAです。

| パス | 説明 |
| :--- | :--- |
| `index.html` | アプリケーションのエントリーポイントとなるHTML |
| `src/main.ts` | Vueアプリケーションの初期化とマウント |
| `src/App.vue` | ルートコンポーネント。各コンポーネントのレイアウトを行います。 |
| `src/components/` | **UIコンポーネント**。見た目と単純なUI操作を担当します。 |
| ├── `BingoDisplay.vue` | 中央の数字表示パネル |
| ├── `BingoControls.vue` | SPIN/RESETボタン |
| ├── `BingoHistory.vue` | 抽選履歴のリスト表示 |
| ├── `SnowEffect.vue` | 背景の雪のアニメーション |
| ├── `AmidaSetup.vue` | あみだくじ設定（名前入力）フォーム |
| ├── `NoticeToast.vue` | 画面上部中央の通知（エラーなど）表示 |
| ├── `AmidaNameInputs.vue` | ビンゴ画面の左右パネルに出す参加者名の入力欄 |
| └── `AmidaBoard.vue` | あみだくじ描画・アニメーション・結果表示 |
| `src/views/` | **ページコンポーネント**。ルーティングに対応する画面全体。 |
| ├── `BingoView.vue` | ビンゴゲーム画面 |
| ├── `AmidaView.vue` | あみだくじ画面（設定・ゲーム） |
| └── `EntryView.vue` | スマホ用の名前入力ページ (`/entry`)。1人分ずつ保存し、ほかの端末の入力を自動で取り込む |
| `src/utils/seed.ts` | シード (16 進数 64 桁) を画面に出す長さに縮める |
| `src/composables/` | **ロジック層**。VueのComposition APIを使用した再利用可能なロジック。 |
| ├── `useBingoGame.ts` | ゲームの進行管理、状態保持、API呼び出しの制御 |
| ├── `useAmida.ts` | あみだくじのデータ取得・更新ロジック |
| ├── `useAmidaGame.ts` | あみだくじの線生成・アニメーション計算ロジック |
| ├── `useNotice.ts` | アプリ全体で共有する通知とエラー文言 |
| ├── `useConnection.ts` | サーバーとの接続状態の定期確認 (`GET /api/health`) |
| ├── `audioContext.ts` | アプリ全体で共有する `AudioContext` |
| ├── `useAudio.ts` | ビンゴ用効果音（ビープ、ファンファーレ）の再生制御 |
| └── `useDrumRoll.ts` | あみだくじ用効果音（ドラムロール、シンバル）の再生制御 |
| `src/services/` | **インフラ層**。外部システム（API）との通信を担当。 |
| ├── `http.ts` | API 呼び出しの共通処理（基準 URL `/api`、エラーを `ApiError` に統一） |
| ├── `bingoApi.ts` | ビンゴ関連APIへのfetch処理をカプセル化 |
| └── `amidaApi.ts` | あみだくじ関連APIへのfetch処理をカプセル化 |
| `src/utils/label.ts` | 添字を A, B, C, ... のラベルに変換する |
