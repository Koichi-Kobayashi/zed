# Zed 日本語言語パック

このリポジトリからビルドした Zed のアプリケーションメニューを日本語にします。

1. リポジトリのルートで `cargo run -p zed` を実行します。
2. 設定画面の「General → Extensions → UI Language Pack」を開きます。
3. **Add Language Pack…** を押し、このフォルダーの [ui-translations.json](./ui-translations.json) を選ぶと日本語に切り替わります。取り込んだパックは **japanese-language-pack** と表示されます。開発用拡張機能としてすでにインストール済みなら、ドロップダウンで **Japanese Language Pack** を選びます。

ドロップダウンで **English (default)** を選ぶと英語に戻ります。設定エディターの項目やコマンドパレット内のコマンド名、macOS の `Window` メニューの見出しは英語で表示されます。

Windows や Linux でメニューを常時表示するには、`title_bar` の `show_menus` を `true` にします。

別の言語パックを作るには、ファイル名に言語名を付けた JSON を用意し、キーにメニューの英語表記、値に翻訳を入れます。キーがない項目や値が空の項目は英語で表示されます。同じ翻訳内容のパックを選ぶと、インストール済みのパックに切り替わります。編集中の翻訳をその場で参照するには、このフォルダーを `zed: install dev extension` で開発用拡張機能としてインストールします。
