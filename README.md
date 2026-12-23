> [!IMPORTANT]
> Remove this line to confirm you've reviewed this PR before submitting.

# Zedz

Zedz は [Zed](https://github.com/zed-industries/zed) の macOS 向けフォークです。[otakakot](https://github.com/otakakot) が以下の機能を追加しました。

- **AI スレッドの分割** — モデルを変更できるスレッドで「Split Thread Right」を選ぶと、右に新しいペインが開きます。各ペインでモデル、入力欄、履歴の表示と検索は独立しています。AI は全ペインの会話を参照できるので、一方で設計を相談し、もう一方で別のモデルに実装を依頼できます。送信は順番に処理され、最後の分割を閉じると全履歴が再び表示されます。
- **AI パネルの別ウィンドウ表示** — AI パネル上部のウィンドウが重なったアイコン（Open Agent in New Window）を押すと、分割したペインや入力中の文章を保ったままパネル全体が別ウィンドウに移り、元の画面でコードを広く表示できます。別ウィンドウの左下向きの矢印が付いたアイコン（Return Agent to Workspace）を押すか、ウィンドウを閉じると元の位置に戻ります。
- **公式 Zed との併用** — [`./script/build-zedz --install`](./script/build-zedz) で `~/Applications/Zedz.app` と専用 CLI `~/.local/bin/zedz` をインストールできます。`zedz .` で現在のディレクトリを開けます。
- **Zed の設定を共有** — 設定やキーバインドは両アプリで同じ `~/.config/zed` を使います。どちらで編集しても両方に反映されます。拡張機能やデータベースはアプリごとに管理します。
- **起動時の[自動更新](./script/update-zedz)** — その日最初の起動時に、バックグラウンドで上流の `main` を確認します。`.github/workflows/`、`docs/`、ルートの `README.md`・`CONTRIBUTING.md`・`AGENTS.md` だけの変更はスキップします。それ以外の更新は専用の Git worktree でローカルの `main` と統合し、関連テストとビルドに成功した場合だけアプリを更新します。変更は次回起動時に反映されます。作業中のファイルやローカルの `main` は変更しません。更新用の作業場所とビルド成果物は `~/Library/Caches/Zedz/` で再利用します。

### Zedz の更新状況と手動更新

画面右下のステータスバーに更新状況を常時表示します。更新があるときは雲と下向き矢印、ビルド中はハンマー、失敗時は警告アイコンに変わります。コンパイル中はハンマーの横に Cargo が報告する進捗率を表示します。テスト用・アプリ本体・CLI の各工程で進捗率はリセットされます。アイコンにポインターを合わせると工程名、完了件数、日時を確認できます。

アイコンをクリックするか、macOS の **Zedz → Update Status…** を開きます。**Check Now** は更新の有無だけを確認します。**Update Now** は当日の自動確認後でも再試行でき、更新があればインストールします。

リポジトリのルートでは `./script/update-zedz --status`（状況表示）、`--check`（確認のみ）、`--manual`（手動更新）も使えます。ログは `~/Library/Logs/Zedz/update.log` に保存されます。

---

# Zed

[![Zed](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/zed-industries/zed/main/assets/badge/v0.json)](https://zed.dev)
[![CI](https://github.com/zed-industries/zed/actions/workflows/run_tests.yml/badge.svg)](https://github.com/zed-industries/zed/actions/workflows/run_tests.yml)

Welcome to Zed, a high-performance, multiplayer code editor from the creators of [Atom](https://github.com/atom/atom) and [Tree-sitter](https://github.com/tree-sitter/tree-sitter).

![Zed screenshot](./assets/readme/screenshot.png)

---

### Installation

On macOS, Linux, and Windows you can [download Zed directly](https://zed.dev/download) or install Zed via your local package manager ([macOS](https://zed.dev/docs/installation#macos)/[Linux](https://zed.dev/docs/linux#installing-via-a-package-manager)/[Windows](https://zed.dev/docs/windows#package-managers)).

Other platforms are not yet available:

- Web ([tracking discussion](https://github.com/zed-industries/zed/discussions/26195))

### Developing Zed

- [Building Zed for macOS](./docs/src/development/macos.md)
- [Building Zed for Linux](./docs/src/development/linux.md)
- [Building Zed for Windows](./docs/src/development/windows.md)

### Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for ways you can contribute to Zed.

Also... we're hiring! Check out our [jobs](https://zed.dev/jobs) page for open roles.

### Licensing

Zed source code is licensed primarily under GPL-3.0-or-later, with Apache-2.0 components where marked.

License information for third party dependencies must be correctly provided for CI to pass.

We use [`cargo-about`](https://github.com/EmbarkStudios/cargo-about) to automatically comply with open source licenses. If CI is failing, check the following:

- Is it showing a `no license specified` error for a crate you've created? If so, add `publish = false` under `[package]` in your crate's Cargo.toml.
- Is the error `failed to satisfy license requirements` for a dependency? If so, first determine what license the project has and whether this system is sufficient to comply with this license's requirements. If you're unsure, ask a lawyer. Once you've verified that this system is acceptable add the license's SPDX identifier to the `accepted` array in `script/licenses/zed-licenses.toml`.
- Is `cargo-about` unable to find the license for a dependency? If so, add a clarification field at the end of `script/licenses/zed-licenses.toml`, as specified in the [cargo-about book](https://embarkstudios.github.io/cargo-about/cli/generate/config.html#crate-configuration).

## Sponsorship

Zed is developed by **Zed Industries, Inc.**, a for-profit company.

If you’d like to financially support the project, you can do so via GitHub Sponsors.
Sponsorships go directly to Zed Industries and are used as general company revenue.
There are no perks or entitlements associated with sponsorship.
