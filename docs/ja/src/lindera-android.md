# Lindera Android

Lindera Android は、Android アプリ（Kotlin・Java）のための [Lindera Java](./lindera-java.md) です。Maven Central のライブラリ `dev.lindera:lindera-android` で、Android の ABI ごとのネイティブライブラリを持つ AAR です。Android 8.0（API レベル 26）以降で動きます。

> [!NOTE]
> Lindera Java と同じく、このバインディングは実験的です。

## API は Lindera Java と同じ

AAR は jar `dev.lindera:lindera` と同じソースから作るので、同じパッケージ `dev.lindera` に同じクラスとメソッドがあり、jar にできることはすべてできます。フィルターやユーザー辞書を使ったトークナイズ、辞書のビルド、学習です。使い方は Lindera Java の章にあり、Android でもそのまま当てはまります。

- [トークナイザー API](./lindera-java/tokenizer_api.md)
- [辞書管理](./lindera-java/dictionary_management.md)
- [テキスト処理パイプライン](./lindera-java/text_processing_pipeline.md)
- [学習](./lindera-java/training.md)
- [寿命、位置、スレッド、エラー](./lindera-java.md#バインディングの仕組み)

## Android で違うところ

- **ネイティブライブラリの読み込み**: Android がアプリのライブラリの中から見つけます。デスクトップでライブラリやディレクトリを指定するシステムプロパティと環境変数は効かず、ネイティブアクセスを有効にする必要もありません。
- **辞書**: アプリには、はじめは辞書のディレクトリがありません。assets かダウンロードから、アプリが作ります。ディレクトリを作らずに、assets から直接読み込むこともできます。[アプリで使う辞書](./lindera-android/dictionaries.md)を参照してください。
- **閉じなかったオブジェクト**: Android に Java の `Cleaner` があるのは API レベル 33 からなので、ライブラリは自前のものを持ちます。デスクトップと同じように、ガベージコレクターが到達できないと見つけたときに解放します。

ライブラリはネットワークを使わず、権限も要りません。

## ドキュメント

- [インストール](./lindera-android/installation.md) -- ライブラリの追加、ABI、R8、ソースからのビルド
- [クイックスタート](./lindera-android/quickstart.md) -- Kotlin と Java でのトークナイズ
- [アプリで使う辞書](./lindera-android/dictionaries.md) -- assets の辞書と、リリースの辞書
