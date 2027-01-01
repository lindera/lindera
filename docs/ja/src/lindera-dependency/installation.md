# インストール

`lindera-dependency` は、Lindera 7.1.0 から crates.io にあります。多くのプログラムは、このクレートに直接は依存しません。Lindera のトークナイザーのトークンフィルター `japanese_dependency` を使います。フィルターは、`lindera` クレート、`lindera` コマンド、各バインディングに入っています。

## トークナイザーの中で使う

フィルターは、`lindera` の `dependency` feature の裏にあります。

```toml
[dependencies]
lindera = { version = "7.1", features = ["dependency"] }
```

`lindera` コマンドとバインディングは、既定のビルドにこの feature を持つので、インストールしたパッケージにフィルターが入っています。コマンド、Python、Node.js、Ruby、PHP、WebAssembly は 7.1.0 から、C の API、Go、.NET、Java は 7.4.0 から、Android のライブラリは 7.5.0 からです。[トークンフィルター](./token_filter.md)と、それぞれのインストールのページを見てください: [コマンド](../lindera-cli/installation.md)、[Python](../lindera-python/installation.md)、[Node.js](../lindera-nodejs/installation.md)、[Ruby](../lindera-ruby/installation.md)、[PHP](../lindera-php/installation.md)、[WebAssembly](../lindera-wasm/installation.md)、[C](../lindera-c/installation.md)、[Go](../lindera-go/installation.md)、[.NET](../lindera-dotnet/installation.md)、[Java](../lindera-java/installation.md)、[Android](../lindera-android/installation.md)。

既定の feature を外してビルドしたコマンドも、フィルターの名前は知っていて、何が足りないかを伝えます。

```text
Error: LinderaError { kind: FeatureDisabled, source: the token filter japanese_dependency needs a build with the feature `dependency` }
```

## クレート

```toml
[dependencies]
lindera-dependency = "7.1"
```

既定のビルドは依存を持たず、`wasm32-unknown-unknown` 向けにビルドできます。Lindera のものでなくても、形態素の列なら受け取れます。[feature フラグ](./architecture.md#feature-フラグ)で、学習、埋め込みのモデルを足します。

このクレートはライブラリです。テキストを解析してラティス形式を書き出すコマンドは `lindera dependency` で、`lindera` コマンドの一部として、既定のビルドに入っています。

```shell
cargo install lindera-cli
```

## モデル

解析には、トークナイザーの辞書に合った[モデルファイル](./model_file.md)が必要です。Lindera は、リリースのたびに、モデルを 4 つ公開します。IPADIC 用が 1 つ（[IPADIC のモデル](./model_file.md#ipadic-のモデル)）と、`unidic`・`unidic-cwj`・`unidic-csj` 用が 1 つずつです（[UniDic のモデル](./model_file.md#unidic-のモデル)）。モデルは、辞書と同じく、パッケージにもクレートにも入っていません。手に入れる方法は 3 つあります。ここでは IPADIC の場合を示します。UniDic の辞書では、`ipadic` のところが辞書の名前になります。

- `lindera dependency download ipadic` は、コマンドのバージョンのモデルをインストールし、モデルファイルのパスを表示します（[`download`](../lindera-cli/commands.md#係り受け解析のモデルのダウンロード)）。
- [リリース](https://github.com/lindera/lindera/releases)のページにある `lindera-dependency-ipadic-<version>.zip` に、モデルファイル `dependency.model` と、その `NOTICE.txt` が入っています。
- `lindera`、コマンド、バインディングの feature `embed-dependency-ipadic`（`lindera-dependency` では `embed-model-ipadic`）で、ビルドに埋め込みます（[埋め込む](./model_file.md#埋め込む)）。

モデルは MIT ライセンスで、表示を添えてあります（[モデルのライセンス](./model_file.md#モデルのライセンス)）。
