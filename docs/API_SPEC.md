# ビンゴシステム API仕様書

## 基本情報

*   **Base URL**: `http://<サーバーのアドレス>:3000/api`(例: `http://localhost:3000/api`)
*   **Content-Type**: `application/json`
*   API はすべて `/api` の下にあります。フロントの画面の URL(`/amida/result` など)と衝突しないようにするためです。

## エンドポイント一覧

| Method | URL | 説明 |
| :--- | :--- | :--- |
| `GET` | `/api/health` | 疎通確認 |
| `GET` | `/api/config` | 画面に渡す設定（演出の速さ）を取得 |
| `GET` | `/api/bingo` | ビンゴの今の状態(履歴・シード)を取得 |
| `POST` | `/api/bingo/draw` | 次の番号を引く |
| `POST` | `/api/bingo/reset` | ビンゴをリセット |
| `GET` | `/api/amida` | あみだくじの設定を取得 |
| `PUT` | `/api/amida` | 参加者の名前をまとめて更新 |
| `PUT` | `/api/amida/guests/{index}` | 参加者1人分の名前を更新 |
| `GET` | `/api/amida/result` | あみだくじの結果を取得 |

## エラーレスポンス

エラーのときは、次の形の JSON と、内容に合ったステータスコードを返します。

```json
{ "error": "未入力の参加者があります: C, F" }
```

| ステータス | 意味 |
| :--- | :--- |
| `400 Bad Request` | リクエストの内容が正しくない(例: 参加者の件数が景品数と違う) |
| `404 Not Found` | URL が存在しない |
| `405 Method Not Allowed` | メソッドが違う(例: `GET /api/bingo/draw`) |
| `409 Conflict` | 今の状態では処理できない(例: 名前が未入力の参加者がいる) |

---

## ビンゴ

### 疎通確認 `GET /api/health`

サーバーが動いているかを確認します。レスポンスは文字列 `ok` です。

```bash
curl http://localhost:3000/api/health
```

---

### 画面に渡す設定 `GET /api/config`

`config.toml` の `[effects]`（演出の速さ）を返します。画面は起動時に1回だけ読み込みます。

```json
{
  "effects": {
    "bingo_spin_ms": 3000,
    "amida_step_ms": 60
  }
}
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `effects.bingo_spin_ms` | `integer` | ビンゴで数字が回る演出の長さ（ミリ秒） |
| `effects.amida_step_ms` | `integer` | あみだくじの線を1区間伸ばす時間（ミリ秒） |

---

### 今の状態を取得 `GET /api/bingo`

これまでの抽選履歴とシード値を返します。ブラウザを再読み込みしたときの復元に使います。状態は変わりません。

```json
{
  "history": [5, 12, 42],
  "max_number": 75,
  "seed": "20261224, 007, 0, 123",
  "seed_hash": "935449bcd55ed8c359cacec00897f1fba93bc5666e7bb813a75c1836646ad730"
}
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `history` | `array<integer>` | これまでに抽選された数字のリスト(古い順) |
| `max_number` | `integer` | 数字の最大値（`config.toml` の `bingo.max_number`。1〜この数を抽選する）。画面の数字表に使う |
| `seed` | `string` | シード。ゲストに見せる、`seeds.txt` に書いた数字列（書いたとおり、`, ` 区切り）。数が無いときは `なし` |
| `seed_hash` | `string` | 内部で乱数の初期化に使うハッシュ（SHA-256、16 進数 64 桁）。確認用 |

---

### 次の番号を引く `POST /api/bingo/draw`

ビンゴの数字を1つ抽選し、結果とこれまでの履歴を返します。状態が変わるので `POST` です。

**数字がまだある場合**
```json
{
  "number": 42,
  "history": [5, 12, 42],
  "seed": "20261224, 007, 0, 123",
  "seed_hash": "935449bcd55ed8c359cacec00897f1fba93bc5666e7bb813a75c1836646ad730"
}
```

**すべての数字を出し切った場合**(異常ではないので `200` を返します)
```json
{
  "number": null,
  "history": [5, 12, 42, ...],
  "seed": "20261224, 007, 0, 123",
  "seed_hash": "935449bcd55ed8c359cacec00897f1fba93bc5666e7bb813a75c1836646ad730"
}
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `number` | `integer` \| `null` | 抽選された数字 (1-75)。出し切った場合は `null` |
| `history` | `array<integer>` | これまでに抽選された数字のリスト(古い順) |
| `seed` | `string` | シード。ゲストに見せる、`seeds.txt` に書いた数字列（書いたとおり、`, ` 区切り）。数が無いときは `なし` |
| `seed_hash` | `string` | 内部で乱数の初期化に使うハッシュ（SHA-256、16 進数 64 桁）。確認用 |

```bash
curl -X POST http://localhost:3000/api/bingo/draw
```

---

### リセット `POST /api/bingo/reset`

履歴を消して、最初からやり直します。

> 乱数は最初のシードに戻るため、リセット後は毎回**同じ並び**で番号が出ます。並びを変えたい場合は、`seeds.txt` の中身を変えてからサーバーを再起動してください。

`GET /api/bingo` と同じ形で返します。

```json
{
  "history": [],
  "max_number": 75,
  "seed": "20261224, 007, 0, 123",
  "seed_hash": "935449bcd55ed8c359cacec00897f1fba93bc5666e7bb813a75c1836646ad730"
}
```

```bash
curl -X POST http://localhost:3000/api/bingo/reset
```

---

## あみだくじ

### 設定を取得 `GET /api/amida`

```json
{
  "guests": ["Alice", "", "Charlie", ...],
  "prize_count": 8,
  "seed": "20261224, 007, 0, 123",
  "seed_hash": "935449bcd55ed8c359cacec00897f1fba93bc5666e7bb813a75c1836646ad730"
}
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `guests` | `array<string>` | 参加者名のリスト。件数は常に `prize_count` と同じ。未入力の箇所は空文字 |
| `prize_count` | `integer` | 景品(参加者)の数 |
| `seed` | `string` | シード。ゲストに見せる、`seeds.txt` に書いた数字列（書いたとおり、`, ` 区切り）。数が無いときは `なし` |
| `seed_hash` | `string` | 内部で乱数の初期化に使うハッシュ（SHA-256、16 進数 64 桁）。確認用 |

---

### 参加者名を更新 `PUT /api/amida`

参加者名のリストを、まとめて置き換えます。途中まで入力した状態を保存できるように、**空欄は許されます**。

**リクエスト**
```json
{
  "guests": ["Alice", "Bob", "", ...]
}
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `guests` | `array<string>` | 参加者名のリスト。件数は `prize_count` と同じでなければならない |

**レスポンス**: `GET /api/amida` と同じ形です。

**エラー**
| ステータス | 条件 |
| :--- | :--- |
| `400` | `guests` の件数が `prize_count` と違う |

```bash
curl -X PUT http://localhost:3000/api/amida \
  -H "Content-Type: application/json" \
  -d '{"guests": ["Alice", "Bob", "Charlie", "Dave", "Eve", "Frank", "Grace", "Heidi"]}'
```

---

### 参加者1人分の名前を更新 `PUT /api/amida/guests/{index}`

参加者1人分の名前だけを更新します。ほかの参加者の名前には触らないので、PC とスマホなど**複数の端末から同時に入力しても上書きし合いません**。画面からの入力はすべてこちらを使います。

*   `index`: 参加者の添字（0 始まり。A が `0`、B が `1` …）

**リクエスト**
```json
{ "name": "Alice" }
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `name` | `string` | 参加者名。空文字にすると未入力に戻る |

**レスポンス**: `GET /api/amida` と同じ形です（全員分の最新の名前が返ります）。

**エラー**
| ステータス | 条件 |
| :--- | :--- |
| `400` | `index` が範囲外（`prize_count` 以上） |

```bash
curl -X PUT http://localhost:3000/api/amida/guests/2 -H "Content-Type: application/json" -d '{"name": "Charlie"}'
```

---

### 結果を取得 `GET /api/amida/result`

誰がどの景品番号に当たったかを返します。結果はサーバーのシード値で決まります。

```json
{
  "pairs": [
    { "guest": "Alice", "prize": 3 },
    { "guest": "Bob", "prize": 1 },
    ...
  ],
  "seed": "20261224, 007, 0, 123",
  "seed_hash": "935449bcd55ed8c359cacec00897f1fba93bc5666e7bb813a75c1836646ad730"
}
```

| フィールド | 型 | 説明 |
| :--- | :--- | :--- |
| `pairs` | `array<object>` | 参加者と景品番号の組のリスト(参加者の入力順) |
| `pairs[].guest` | `string` | 参加者名 |
| `pairs[].prize` | `integer` | 景品番号(1 始まり) |
| `seed` | `string` | シード。ゲストに見せる、`seeds.txt` に書いた数字列（書いたとおり、`, ` 区切り）。数が無いときは `なし` |
| `seed_hash` | `string` | 内部で乱数の初期化に使うハッシュ（SHA-256、16 進数 64 桁）。確認用 |

**エラー**
| ステータス | 条件 |
| :--- | :--- |
| `409` | 名前が未入力の参加者がいる。`error` に未入力の参加者のラベルが入る(例: `未入力の参加者があります: C, F`) |

```bash
curl http://localhost:3000/api/amida/result
```

---

## 変更前の API との対応

| 変更前 | 変更後 |
| :--- | :--- |
| `GET /next_number` | `POST /api/bingo/draw` |
| `POST /reset` | `POST /api/bingo/reset` |
| `GET /amida` | `GET /api/amida`(`items` → `guests`、`message` は削除) |
| `POST /amida` | `PUT /api/amida`(`items` → `guests`) |
| `GET /amida/result` | `GET /api/amida/result`(`items: [[景品番号, 名前]]` → `pairs: [{guest, prize}]`) |
