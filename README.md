# Christmas Bingo System 🎄

クリスマスイベントを盛り上げるための、リッチな演出付きビンゴ抽選システムです。
Rust (Axum) による堅牢なバックエンドと、Vue.js によるインタラクティブなフロントエンドで構成されています。

## 📚 ドキュメント

プロジェクトの詳細な情報は `docs/` ディレクトリに集約されています。

| ドキュメント | 説明 | 対象読者 |
| :--- | :--- | :--- |
| [📄 仕様書 (Specification)](docs/SPECIFICATION.md) | システムの機能要件、画面構成、全体概要。 | 全員 |
| [📖 操作マニュアル (User Manual)](docs/USER_MANUAL.md) | 当日のオペレーター・司会者向けの操作手順書。 | 利用者 |
| [🏗️ アーキテクチャ設計書 (Architecture)](docs/ARCHITECTURE.md) | クラス図、シーケンス図を用いた内部設計の詳細。 | 開発者 |
| [🔌 API仕様書 (API Spec)](docs/API_SPEC.md) | バックエンドAPIのエンドポイント定義と使用例。 | 開発者 |
| [📂 ディレクトリ構造 (Directory Structure)](docs/DIRECTORY_STRUCTURE.md) | ファイル構成と各モジュールの責務解説。 | 開発者 |
| [🚀 デプロイメントガイド (Deployment)](docs/DEPLOYMENT.md) | 実行ファイルのビルドと、本番環境への配置手順。 | インフラ/運用 |

## 🚀 クイックスタート (開発者向け)

開発環境（Rust, Node.js）が整っている場合の起動手順です。

当日用には `./scripts/build-release.ps1` で `release/` フォルダを作り、`backend.exe` をダブルクリックするだけで動きます（画面と API を1つの exe が配信します）。
詳しくは [デプロイメントガイド](docs/DEPLOYMENT.md) を参照してください。

### 前提条件
- **Rust**: 最新の安定版 (cargo)
- **Node.js**: v18以上 (npm)

### 起動方法

本システムはバックエンドとフロントエンドを別々のターミナルで起動する必要があります。

#### 1. バックエンドの起動
```bash
cd backend
cargo run
```
サーバーが `http://0.0.0.0:3000` で起動します。
`frontend/dist` がビルド済みであれば、`http://localhost:3000/` で画面も開けます。

#### 2. フロントエンドの起動
別のターミナルを開いて実行してください。
```bash
cd frontend
npm install
npm run dev
```
ブラウザで表示されるURL（通常は `http://localhost:5173`）にアクセスしてください。

- フロントは API を同じオリジンの `/api` に送ります。開発中は Vite の proxy が `/api` を `http://localhost:3000` に転送するので、CORS の設定は不要です。
- 同じ LAN の別の端末からも、表示される `Network:` の URL で開発サーバーを開けます。
- 別のホストのバックエンドを使いたいときだけ、環境変数 `VITE_API_BASE`（例: `http://192.168.0.10:3000/api`）を設定します。

### 機能へのアクセス
- **ビンゴ**: `http://localhost:5173/`
- **あみだくじ**: `http://localhost:5173/amida`

## ⚙️ 設定

設定は `config.toml` 1つにまとめています。`backend/config.example.toml` をコピーして `config.toml` という名前で使います（`config.toml` は Git管理外）。
`backend.exe` は `config.toml` を **exe と同じフォルダ → カレントディレクトリ** の順に探します。見つからなければデフォルト値で起動します。
変更後はバックエンドの再起動が必要です。起動時に、読み込んだファイルの場所と値がログに出ます。

```toml
port = 3000            # 待ち受けるポート番号
quiet = false          # true で起動時の表示を「読み込んだシード」と警告・エラーだけにする

[bingo]
max_number = 75        # ビンゴの最大数 (1〜255)

[amida]
prize_count = 8        # あみだくじの景品数 (2〜26。ラベルは A〜Z)

[effects]              # 演出の速さ (小さいほど速い)
bingo_spin_ms = 3000   # ビンゴで数字が回る演出の長さ (ミリ秒、500〜20000)
amida_step_ms = 60     # あみだくじの線を1区間伸ばす時間 (ミリ秒、10〜1000)

[seed]
file = "seeds.txt"     # シードを決めるファイル (各行に 0 以上の整数。SHA-256 で 256 ビットのシードにする)
# value = 12345        # シードを直接指定する場合 (file より優先。桁の多い数は "…" で文字列にする)
```

- 値が範囲外のときは、理由を表示して起動を止めます。
- 環境変数 `BINGO_PORT` でポート番号を上書きできます。
- 起動時の表示が多すぎる場合は、`quiet = true` にするか `backend.exe --quiet`（`-q`）で起動すると、読み込んだシードと警告・エラーだけを表示します。
- 以前の `prize.txt` も、`config.toml` が無い場合に限り景品数として読み込みます（`config.toml` への移行をおすすめします）。

## 🧪 テスト

```bash
# バックエンド (ドメイン・設定・保存・API 全体)
cd backend
cargo test

# フロントエンド
cd frontend
npm run test:run     # vitest (1回だけ実行)
npm run typecheck    # vue-tsc による型チェック
```

> Windows の Git Bash で `cd /c/...` から vitest を実行すると、パスが小文字の `c:/` になって `No test suite found` になることがあります。PowerShell から実行してください。

## 🛠️ 技術スタック
- **Backend**: Rust, Axum, Tokio
- **Frontend**: Vue.js 3, TypeScript, Vite
- **Audio**: Web Audio API
