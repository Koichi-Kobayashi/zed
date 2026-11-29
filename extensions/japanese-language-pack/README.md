# Zed 日本語言語パック

このリポジトリからビルドした Zed のメニューと設定画面を日本語にします。設定画面では、サイドメニューから開く各カテゴリの見出し、項目名、説明、選択肢を翻訳しています。個別の設定ツールやエラーの詳細には英語で表示される箇所があります。

1. リポジトリのルートで `cargo run -p zed` を実行します。
2. 設定画面の「General → Extensions → UI Language Pack」を開きます。
3. **Add Language Pack…** を押し、このフォルダーの [ui-translations.json](./ui-translations.json) を選ぶと日本語に切り替わります。取り込んだパックは **japanese-language-pack** と表示されます。開発用拡張機能としてすでにインストール済みなら、ドロップダウンで **Japanese Language Pack** を選びます。以前にファイルを取り込んだ場合は、同じ手順で最新版を取り込めます。

ドロップダウンで **英語（既定）** を選ぶと英語に戻ります。設定画面では翻訳済みの項目を日本語と英語の両方で検索できます。コマンドパレット内のコマンド名と macOS 標準の `Window` メニューの見出しは英語で表示されます。

Windows や Linux でメニューを常時表示するには、`title_bar` の `show_menus` を `true` にします。

別の言語パックを作るには、ファイル名に言語名を付けた JSON を用意します。`menu` では画面に表示される英語表記をキーにします。`settings` では設定画面のサイドメニューに沿って、カテゴリ、セクション、項目を `.` でつなぎます。各部分は英語表記をスネークケースにしたものです。

```json
{
  "menu": { "File": "ファイル" },
  "settings": {
    "appearance.label": "外観",
    "appearance.buffer_font.label": "エディターのフォント",
    "appearance.buffer_font.font_features.label": "フォント機能",
    "appearance.buffer_font.font_features.description": "エディターのテキスト描画で有効にする OpenType 機能を指定します。",
    "appearance.buffer_font.line_height.options.comfortable": "ゆったり"
  }
}
```

見出しや項目名には `.label`、説明には `.description`、選択肢には `.options.<値>`、アクションのボタンには `.button` を使います。選択肢によって表示される追加項目は親項目の下に置きます。画面共通の文言は、例えば `common.search_settings` のように `common` に置きます。文章中の `{query}` や `{scope}` は表示時に置き換わるので、訳文にもそのまま残します。

未翻訳の項目は英語で表示されます。フォント名やテーマ名などは登録されている名前をそのまま表示します。設定キーに英語表記を使う旧形式と、メニューだけを収めたフラットな JSON も読み込めます。同じ翻訳内容のパックを選ぶと、インストール済みのパックに切り替わります。編集中の翻訳を参照するには、このフォルダーを `zed: install dev extension` で開発用拡張機能としてインストールします。
