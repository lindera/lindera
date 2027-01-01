# Lindera WASM

Lindera WASM は、[wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/) を使用して構築された Lindera 形態素解析エンジンの WebAssembly バインディングです。Web ブラウザ、Node.js、バンドラー環境で日本語、韓国語、中国語のテキストトークナイズを直接実行できます。

## 配布しているパッケージ

npm の `lindera-wasm` パッケージは、[wasm-pack](https://wasm-bindgen.github.io/wasm-pack/) の `web` ターゲットで作った 1 つのビルドです。ES Modules なので、ビルドステップなしでブラウザから使え、Webpack・Vite・Rollup などのバンドラーからも使えます。[なぜ web ターゲットのみなのか](./lindera-wasm/installation.md#なぜ-web-ターゲットのみなのかbundler-ではなく)を参照してください。

## 辞書

パッケージに辞書は入っていません。プログラムが実行時に、ファイルの中身から読み込みます。[辞書の入手](./lindera-wasm/installation.md#辞書の入手)を参照してください。自分でビルドするときは、feature フラグで辞書を埋め込めます：

| Feature フラグ | 辞書 | 言語 |
| --- | --- | --- |
| （なし） | 埋め込み辞書なし | -- |
| `embed-ipadic` | IPADIC | 日本語 |
| `embed-unidic` | UniDic | 日本語 |
| `embed-sudachidict` | SudachiDict | 日本語 |
| `embed-jumandic` | JUMAN 辞書 | 日本語 |
| `embed-ko-dic` | ko-dic | 韓国語 |
| `embed-cc-cedict` | CC-CEDICT | 中国語 |
| `embed-jieba` | Jieba | 中国語 |
| `embed-cjk` | IPADIC + ko-dic + Jieba | CJK |

## セクション

- [インストール](./lindera-wasm/installation.md) -- lindera-wasm パッケージのビルドとインストール
- [クイックスタート](./lindera-wasm/quickstart.md) -- 最小限の動作例
- [Tokenizer API](./lindera-wasm/tokenizer_api.md) -- JavaScript/TypeScript の完全な API リファレンス
- [辞書管理](./lindera-wasm/dictionary_management.md) -- 辞書の読み込みとビルド
- [ブラウザでの使用](./lindera-wasm/browser_usage.md) -- Web アプリケーションとの統合
- [OPFS 辞書ストレージ](./lindera-wasm/opfs.md) -- OPFS による辞書の永続キャッシュ
