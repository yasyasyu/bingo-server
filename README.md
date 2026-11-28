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

### 景品数の変更 (あみだくじ)
あみだくじの景品数（参加者数）は、ルートディレクトリの `prize.txt` で設定できます。
デフォルトは `8` です。変更後はバックエンドの再起動が必要です。

```text
8
```

## 🛠️ 技術スタック
- **Backend**: Rust, Axum, Tokio
- **Frontend**: Vue.js 3, TypeScript, Vite
- **Audio**: Web Audio API
