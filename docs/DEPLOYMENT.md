# デプロイメントガイド (Deployment Guide)

このドキュメントでは、開発環境（Rust コンパイラや Node.js）がインストールされていない PC で、本システムを動かす手順を解説します。

当日の PC に必要なのは **`release` フォルダだけ**です。Node.js や Python、Web サーバーは要りません。
`backend.exe` が画面（フロントエンド）と API の両方を配信します。

## 1. ビルド (開発機での作業)

開発機の PowerShell 7 で、リポジトリのルートから次を実行します。

```powershell
./scripts/build-release.ps1
```

フロントエンドのビルド（`npm ci` → `npm run build`）と、バックエンドのリリースビルド（`cargo build --release`）をまとめて行い、`release/` フォルダに必要なファイルを集めます。

```text
release/
├── backend.exe   ← ダブルクリックで起動
├── dist/         ← フロントエンド (画面) のファイル
├── config.toml   ← 設定 (ポート・景品数・シード)
├── allow-firewall.cmd  ← スマホからつながるようにファイアウォールを許可 (PC ごとに初回 1 回)
└── allow-firewall.ps1
```

### GitHub Actions でビルドする場合

`v1.0.0` のようなタグを push すると、CI (`.github/workflows/ci.yml`) が Windows 上で同じスクリプトを実行し、`release` フォルダを成果物 (Artifacts) として保存します。
当日の PC には、Actions の実行結果のページからダウンロードして展開するだけで済みます。

## 2. 配置と起動 (当日の PC での作業)

1.  **コピー**: `release` フォルダを、当日の PC の好きな場所（例: デスクトップ）にコピーします。
2.  **設定ファイル**:
    *   `config.toml` で景品数などを確認・変更します（`backend/config.toml` があればそれが、無ければ `config.example.toml` の内容がコピーされています）。
    *   必要に応じて、`seeds.txt`（乱数のシード）を `backend.exe` と同じフォルダに置きます。
    *   ショートカットから起動しても、設定ファイルは **exe と同じフォルダ**から読み込まれます。
3.  **起動**: `backend.exe` をダブルクリックします。次のように表示されれば起動成功です。ウィンドウは開いたままにしてください。

    ```text
    config: C:\...\release\config.toml
      port = 3000, bingo.max_number = 75, amida.prize_count = 8
    Calculated seed: 123456
    serving frontend from C:\...\release\dist
    listening on 0.0.0.0:3000
      この PC から:       http://localhost:3000/
      同じ LAN の端末から: http://192.168.x.x:3000/
      スマホで名前を入力: http://192.168.x.x:3000/entry
    ```

4.  **ブラウザで開く**: 表示された URL をブラウザで開きます。
    *   ビンゴ: `http://localhost:3000/`
    *   あみだくじ: `http://localhost:3000/amida`

### Windows ファイアウォールについて

スマホなど別の端末からつなぐ場合は、**`allow-firewall.cmd` をダブルクリック**してください（PC ごとに初回 1 回、管理者権限の確認が出ます）。
ポート（`config.toml` の `port`、既定 3000）の受信を「プライベート」ネットワークで許可します。exe の場所ではなくポートで許可するので、フォルダをコピーし直しても有効です。

初回起動時に、Windows ファイアウォールの許可ダイアログが出ることがあります。
**「プライベートネットワーク」を許可**してください。許可しないと、同じ LAN の別の端末（プロジェクターにつないだノート PC、タブレット、スマホなど）から開けません。

## 3. 構成図

```text
[当日の PC]
└── release/
    ├── backend.exe  (ポート 3000 で待機)
    │     ├─ /api/...  → API
    │     └─ それ以外  → dist/ の画面 (どの URL でも index.html を返す)
    ├── dist/
    ├── config.toml
    ├── seeds.txt    (任意)
    └── data/        (起動すると自動で作られる。抽選履歴などの保存先)

[同じ LAN の端末] ── http://<PC の IP>:3000/ ──▶ backend.exe
```

### 起動時の表示を減らす

`config.toml` に `quiet = true` を書くか、`backend.exe --quiet` で起動すると、読み込んだシードと警告・エラーだけを表示します。

### 状態の保存 (`data/` フォルダ)

抽選履歴とあみだくじの参加者名は、`config.toml` と同じフォルダ（無ければ exe と同じフォルダ）の `data/` に自動で保存されます。
`backend.exe` を再起動すると続きから再開します。完全に初期化したいときは、画面の RESET を押すか、`data/` を削除してください。

## 4. 動作確認のチェックリスト

1.  `release/` を別のフォルダ（例: デスクトップ）にコピーし、`backend.exe` をダブルクリックで起動する
2.  `http://localhost:3000/` を開いてビンゴが動く
3.  `/amida/result` を直接開いたり、再読み込みしたりしても画面が出る
4.  同じ LAN の別の端末（スマホなど）から `http://<IP>:3000/` を開いて動く

## 5. 補足: 手動でビルドする場合

スクリプトを使わない場合は、次の手順と同じです。

```bash
cd frontend && npm ci && npm run build      # frontend/dist ができる
cd ../backend && cargo build --release      # backend/target/release/backend.exe ができる
```

`backend.exe` は、`dist` フォルダを **exe の隣 → カレントディレクトリ → `../frontend/dist`** の順に探します。
見つからない場合は API だけを配信します（その場合は開発用の `npm run dev` で画面を開いてください）。
