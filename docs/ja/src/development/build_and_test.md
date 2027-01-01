# ビルドとテスト

## ビルド

### デフォルトビルド

ワークスペースを、各クレートのデフォルトの feature でビルドします（[Feature フラグ](./feature_flags.md)を参照）：

```bash
cargo build
```

### 学習機能付きビルド

CRF ベースの辞書学習機能を含めてビルドします：

```bash
cargo build --features train
```

### CLI のみビルド

```bash
cargo build -p lindera-cli
```

CLI ではデフォルトで `train` feature が有効になっています。

## テスト

### 単一テスト

クレート内の特定のテストを実行します（開発時はこちらを推奨）：

```bash
cargo test -p <crate> <test_name>
```

### 学習機能のテスト

```bash
cargo test -p lindera-trainer
```

### クレート単位の全機能テスト

単一クレートの全テストスイートを実行します：

```bash
cargo test -p <crate> --all-features
```

> 注意: CI では `--all-features` は使用されません。各クレートに対してキュレートされた個別の feature の組み合わせでテストを実行します（`.github/workflows/regression.yml` を参照）。Makefile のクレート別パターンターゲット（`make test-<crate>`、`make lint-<crate>`）は CI と同じ feature の組み合わせを適用するため、ローカルでの実行方法としては最も近い代替手段です。CI はさらに、`lindera-segmenter` と `lindera` をすべての辞書を埋め込んだ状態でもう一度テストし（Linux のみ）、ほかの辞書の feature でだけ有効になるテストも実行します。ローカルで同じことをするには、`cargo test -p lindera --features embed-ipadic,embed-ipadic-neologd,embed-unidic,embed-sudachidict,embed-jumandic,embed-ko-dic,embed-cc-cedict,embed-jieba` を実行します（`lindera-segmenter` も同様）。UniDic CWJ と UniDic CSJ はこれに含めません。どちらも、埋め込むとコンパイルに 8〜11 GiB のメモリを使い、テストのバイナリごとに 1.2 GB が入るためです。CI はそれぞれを読むテストだけを流します: `cargo test -p lindera --features embed-unidic-cwj --test golden_tokenization --test embedded_zero_copy_matrix` と、その `embed-unidic-csj` 版です。
>
> 注意: 辞書クレートは build script で辞書を作り、辞書ごとに数秒から数分かかります。CI は作った辞書を `actions/cache` で実行をまたいで残し、辞書ごとに 1 つのエントリにします（`.github/actions/dictionary-cache`）。そのため、`lindera-dictionary`・辞書クレート・`Cargo.lock` が変わらない実行では、辞書を作り直しません。保存するのは `main` の実行だけで、pull request は `main` が保存したものを読みます。ローカルでは `LINDERA_BUILD_DICTIONARY_CACHE_DIR` を設定すると、ターゲットディレクトリや worktree をまたいで共有できます。詳しくは[環境変数](../getting_started/environment_variables.md#lindera_build_dictionary_cache_dir)を参照してください。

### ワークスペース全体のテスト

```bash
cargo test
```

## 品質チェック

### フォーマットチェック

コードのフォーマットがプロジェクトのスタイルに一致しているか確認します：

```bash
cargo fmt --all -- --check
```

フォーマットを自動修正するには：

```bash
cargo fmt --all
```

> 注意: `cargo fmt` が整形するのは Rust のコードだけです。言語バインディングでは、`make format-lindera-<binding>` がバインディングの言語のコードも整形します。使うツールと版は、`make lint-lindera-<binding>` が検査に使うものと同じです（下記を参照）。`make lint-scripts` が検査する、クレートの外のファイルは、`make format-scripts` が同じように整形します。

### リント

Clippy を警告をエラーとして扱うモードで実行します：

```bash
cargo clippy -- -D warnings
```

> 注意: CI は各クレートに対して、そのクレートのテストと同じ feature で `cargo clippy --all-targets -- -D warnings` を実行します（`.github/workflows/test-crate.yml` と、`.github/workflows/regression.yml` の言語バインディングのジョブを参照）。そのため、テストのコードも lint されます。`make lint-<crate>` は同じ clippy のコマンドを実行します。PR を開く前にローカルで（例えば `make lint` 経由で）clippy を実行してください。
>
> 言語バインディングでは、`make lint-lindera-<binding>` が続けて、そのバインディングの CI ジョブと同じく言語側の linter を実行します。Python は ruff、Node.js と WASM は Prettier、Ruby は RuboCop、PHP は PHP CS Fixer、Java は google-java-format（Spotless から呼びます）、Android は Spotless と Android lint、Go は `gofmt`、.NET は `dotnet format` です。`gofmt` と `dotnet format` は、インストール済みのツールチェーンのものを使います。ほかのツールのバージョンは固定してあるので（ruff と Prettier は `Makefile`、RuboCop は `lindera-ruby/Gemfile`、PHP CS Fixer は `composer.json`、google-java-format は `lindera-java/pom.xml`、Spotless と Android Gradle plugin は `lindera-android/build.gradle.kts`）、ツールの新しいリリースが、変更していないコードで CI を失敗させることはありません。ターゲットは固定した版を自分でインストールするので、その言語のツールチェーン（Python 3、npx の使える Node.js、Bundler、Composer、JDK、Android では Android SDK も）とネットワークへの接続が必要です。
>
> `make lint-scripts` は、どのバインディングにも属さない手書きのファイルを、CI の `Lint scripts` ジョブと同じく lint します。対象は、バインディングが共有する `scripts/benchmarks/` のベンチマーク一式、`scripts/dependency/` の Python のスクリプトと `scripts/version_mentions.py`、docs が読み込む JavaScript（`docs/mermaid-init.js` と `docs/ja/mermaid-init.js`）です。同じ固定版のツールを使い、各ファイルにはその言語のバインディングの規則を当てるので、4 つの言語のツールチェーンがすべて必要です。`make lint` は、クレートの後にこれも実行します。

### memmap2 のリンク

`memmap2` が `mmap` feature のあるビルドにだけリンクされることを確かめます:

```bash
make check-memmap2
```

> 注意: CI は `Check memmap2 linkage` ジョブで `make check-memmap2` を実行します。`lindera`、`lindera-segmenter`、`lindera-trainer` の `mmap` ありとなしのビルドについて `cargo tree -i memmap2` を実行します（`scripts/check_memmap2.sh`）。ワークスペースは `lindera-dictionary` にデフォルト feature なしで依存します。デフォルト feature を残した依存があると、すべてのビルドに `memmap2` がリンクされます（#1414）。

## ドキュメント

### API ドキュメント

Rust の API ドキュメントを生成して開きます：

```bash
cargo doc --no-deps --open
```

各クレートの API ドキュメントに rustdoc の警告（壊れた intra-doc link や、公開項目から private 項目へのリンクなど）がないかを確認します：

```bash
make check-docs
```

> 注意: CI は `make check-docs` を実行し、rustdoc の警告が 1 つでもあれば失敗します。言語バインディング以外のクレートを、すべての feature を有効にして文書化します。ライブラリは 2 回文書化し、1 回目は docs.rs が公開するのと同じく公開項目だけ、2 回目は private 項目も含めます。private 項目の doc コメントを検査するのは 2 回目だけです。続けて、CLI のコードがある `lindera-cli` のバイナリを private 項目も含めて文書化します。ダミーの辞書（`DOCS_RS=1`）を使い、専用の target ディレクトリ `target/check-docs` でビルドするので、辞書をダウンロードせず、`target/` にも影響しません。

言語バインディングは、ビルドにそれぞれの言語のツールチェーンが必要なため、1 つずつ検査します：

```bash
make check-docs-lindera-python   # -c、-java、-android、-nodejs、-ruby、-php、-wasm も同様
```

> 注意: 各バインディングの CI ジョブがそれぞれのターゲットを実行し、rustdoc の警告が 1 つでもあれば失敗します。ターゲットはバインディングを 2 回文書化します。1 回目は公開項目だけ、2 回目は private 項目も含めます。feature はデフォルトのままです。項目の有無を切り替える feature は、テスト用の関数を足す `test-hooks` を除いて、すべてデフォルトで有効です。`lindera-c`・`lindera-java`・`lindera-nodejs` のターゲットは、`test-hooks` も付けます。辞書はビルドしません。`-java` は Javadoc も検査します。`-android` が検査するのは Javadoc だけで、Android SDK が必要です。`lindera-ruby` は `make test-lindera-ruby` と同じ RbConfig のラッパーを通して実行し、`lindera-wasm` は `wasm32-unknown-unknown` 向けに文書化します。

### mdBook ドキュメント

ユーザー向けドキュメントをビルドします：

```bash
mdbook build docs
```

`http://localhost:3000` でローカルプレビュー：

```bash
mdbook serve docs
```

### Markdown リント

ドキュメントの Markdown スタイルの問題をチェックします：

```bash
markdownlint-cli2 "docs/src/**/*.md"
```

ルールはリポジトリルートの `.markdownlint.json` で設定されています。
