# 瞬間退避くん（`stk`）

指定したフォルダ/ファイルを監視し、更新を検知したら別フォルダへコピーして「退避」を積み上げていくCLIです。

## 特徴

- `watch` でフォルダ/ファイルを監視
- `-o` 未指定時は `./stk_{監視対象名}` に退避
- 退避ファイルは上書きしない（`<元名>_<unix秒>_<ナノ秒>` のsuffixで保存）
- 監視対象がフォルダの場合、相対パスのディレクトリ構造も維持して退避
- 一時ファイルっぽい名前/拡張子（`.swp`/`.tmp`/`~` など）を除外
- 保存時に複数イベントが発生しても、デバウンス＋更新時刻の重複排除で退避数を抑制

## インストール

### Cargo（ローカルから）

```bash
cargo install --path .
```

### インストールせずに試す

```bash
cargo run --bin stk -- watch ./path/to/dir
```

### ビルド

```bash
cargo build --release --bin stk
```

生成物は `target/release/stk`（Windows では `stk.exe`）です。

## 使い方

### フォルダ監視

```bash
stk watch ./path/to/dir
```

### ファイル監視

```bash
stk watch ./path/to/file.txt
```

### 退避先を指定

```bash
stk watch ./path/to/dir -o ./backup
```

### ヘルプ

```bash
stk --help
stk watch --help
```

## 動作仕様（現状）

- 監視対象がフォルダの場合は再帰的に監視します。
- 退避先が監視対象配下にあっても、退避先配下のイベントは無視します。
- 退避名は `元ファイル名 + "_" + タイムスタンプsuffix` です。
  - 例: `example_1730000000_123456789.txt`
  - 同名衝突時はさらに追加のsuffixを付与して回避します。
- 保存1回で複数イベントが来ることがあるため、一定時間（デフォルト `250ms`）のデバウンスで「落ち着いてから」退避します。
- 除外対象（例）
  - プレフィックス: `~$` / `.#` / `.~` / `.goutputstream-`
  - サフィックス: `~` / `#...#`
  - 拡張子: `swp` / `swo` / `swx` / `tmp` / `temp` / `bak` / `part` / `crdownload`
  - ファイル名: `.DS_Store` / `4913`

## 開発

```bash
cargo fmt
cargo check --bin stk
```

## Contributing

- Issue / PR歓迎です（小さな改善でもOK）
- まずは `cargo fmt` と `cargo check --bin stk` が通る状態にしてください

## アーキテクチャ

- Application: ユースケース/抽象（`src/application/...`）
- Infrastructure: `notify` やFSアクセスの実装（`src/infrastructure/...`）
- Presentation: CLI/DI（`src/presentation/...`）

## ライセンス

`LICENSE` を参照してください。
