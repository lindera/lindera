# 辞書のリリース

Lindera のリリースは、公式の 10 個の辞書（IPADIC、IPADIC NEologd、UniDic、UniDic CWJ、UniDic CSJ、SudachiDict、JUMAN 辞書、ko-dic、CC-CEDICT、Jieba）をソースからビルドし、そのバージョンのリリースのページに、バイナリと一緒に置きます（[#1362](https://github.com/lindera/lindera/issues/1362)）。`lindera dictionary download` はこのアーカイブをインストールし、crates.io の辞書クレートの `embed-*` のビルドは、辞書をソースからビルドする代わりにこのアーカイブを埋め込みます（[#1336](https://github.com/lindera/lindera/issues/1336)）。このページでは、公開するもの、ビルドが辞書を得る方法、リリースの手順を説明します。

公開して埋め込むのは、この 10 個の辞書だけです。利用者がビルドする辞書は埋め込みません。`lindera dictionary build` でビルドし、実行時にそのディレクトリから読み込みます。

## 公開するもの

リリース `v<バージョン>` には、辞書ごとに 1 つのアーカイブ `lindera-<名前>-<バージョン>.zip` があります。たとえば `v7.5.0` の `lindera-ipadic-7.5.0.zip` です。アーカイブには `lindera-<名前>` という名前のディレクトリが 1 つあり、辞書クレートが埋め込む 9 つのファイル（`char_def.bin`、`matrix.mtx`、`dict.trie`、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words`、`unk.bin`、`metadata.json`）と、クレートの `NOTICE.txt` が入っています。`metadata.json` の `lindera_version` は、そのリリースのバージョンです。`lindera dictionary download` は、入っている辞書の `lindera_version` が CLI のバージョンと同じときだけ最新とみなします。

アーカイブは、タグで `release.yml` の `build-dictionary` のジョブがビルドします。crates.io に公開した辞書クレートがアーカイブを固定しているので、リリースのアーカイブは置き換えも削除もしません。

## ビルドが辞書を得る方法

crates.io に公開した辞書クレートには、`metadata.json` の隣に `prebuilt.json` があります。リリースが、クレートを公開する直前に書いたものです。

```json
{
  "key": "lindera-ipadic",
  "format_version": 3,
  "base_url": "https://github.com/lindera/lindera/releases/download",
  "path": "v7.5.0/lindera-ipadic-7.5.0.zip",
  "sha256": "<アーカイブの SHA-256>"
}
```

そのクレートの `embed-*` のビルドは、アーカイブ（`base_url` と `path` を `/` でつないだ URL）をダウンロードし、`sha256` と照合します。さらに、`key` のディレクトリに 9 つのファイルがあり、`metadata.json` がクレートに合うことを確かめてから埋め込みます。ダウンロードや確かめに失敗したビルドは、確かめていないものを埋め込んだり、ソースからのビルドに切り替えたりせずに、エラーで止まります。

リポジトリには `prebuilt.json` がありません。リポジトリからのビルド（`main`、pull request、git の依存）は、すべての辞書をソースからビルドします。ビルドした辞書は `LINDERA_BUILD_DICTIONARY_CACHE_DIR` に残せて、CI はそのディレクトリをキャッシュに保存します（[#1337](https://github.com/lindera/lindera/issues/1337)）。[`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`](../getting_started/environment_variables.md#lindera_build_dictionary_from_source) を設定すると、公開したクレートでもソースからビルドします。

## ソースのアーカイブ

5 つの辞書のソースのアーカイブは lindera.dev に置いています。UniDic、UniDic CWJ、UniDic CSJ のソースは、国立国語研究所のパッケージ `unidic-mecab-2.1.2_src.zip`（134 MiB）、`unidic-cwj-202512_full.zip`（2.77 GiB）、`unidic-csj-202512_full.zip`（2.81 GiB）そのもので、国立国語研究所の公式の URL から取得します（[#216](https://github.com/lindera/lindera/issues/216)、[#1358](https://github.com/lindera/lindera/issues/1358)、[#1384](https://github.com/lindera/lindera/issues/1384)）。ko-dic のソースは、mecab-ko-dic の公式のリリース `mecab-ko-dic-2.1.1-20180720.tar.gz`（47 MiB）そのもので、上流のリポジトリの Bitbucket の Downloads から取得します（[#1386](https://github.com/lindera/lindera/issues/1386)）。JUMAN 辞書のソースは、MeCab のリポジトリにある mecab-jumandic 7.0-20130310 です。GitHub が taku910/mecab の commit について配るアーカイブ `mecab-61b90ba6e669dc2d7d533d4a80d206f3b31d52b1.tar.gz`（45 MiB）を取得し、その中の `mecab-jumandic/` だけを読みます（[#1466](https://github.com/lindera/lindera/issues/1466)）。Lindera が運用していないサーバーから実行のたびに取得しないように、`release.yml` の `build-dictionary` のジョブは、UniDic、ko-dic、JUMAN 辞書のアーカイブを `actions/cache`（`.github/actions/source-archive-cache`）で実行をまたいで保存します。キーはファイル名と SHA-256 で、ダウンロードするのは、ソースのアーカイブが新しくなったときと、キャッシュが消されたときだけです。UniDic CWJ と UniDic CSJ のアーカイブは、実行のたびにダウンロードします。この 2 つだけで、リポジトリのキャッシュの 10 GB の半分を超えるためです（[#1669](https://github.com/lindera/lindera/issues/1669)）。

## lindera-dependency のモデル

リリースは、同じ形でアーカイブをもう 4 つ公開します。[`lindera-dependency`](../lindera-dependency/model_file.md#ipadic-のモデル) のモデルで、スキーマのある辞書ごとに 1 つ、`ipadic`・`unidic`・`unidic-cwj`・`unidic-csj` の `lindera-dependency-<辞書>-<バージョン>.zip` です（[#1440](https://github.com/lindera/lindera/issues/1440)、[#1441](https://github.com/lindera/lindera/issues/1441)）。以下は IPADIC について書いていますが、4 つとも同じです。中身は `lindera-dependency-ipadic` という名前のディレクトリ 1 つで、`dependency.model`、リリースのバージョンを `lindera_version` として持つ `model.json`、`NOTICE.txt` が入ります。`lindera dependency download ipadic` がこれをインストールします。インストール済みのモデルを現行とみなすのは、辞書と同じく、そのバージョンが CLI のバージョンと同じときだけです。

`release.yml` の `build-dependency-model` ジョブが、`scripts/dependency/build_model.sh` でモデルを作ります。UD Japanese-GSD と UD Japanese-PUD を固定の commit で GitHub から取り、train のファイルでモデルを学習し、学習に使っていないファイルで測ります（`scripts/dependency/model_accuracy.py`）。数は `scripts/dependency/model_accuracy_<辞書>.json` の値、つまりドキュメントの数字と同じでなければなりません。違う数字のモデルができたリリースは、何かを上げる前に、そこで止まります。ジョブは辞書ごとに 1 回動きます。IPADIC のモデルは、コマンドに埋め込んだ IPADIC で学習します。UniDic のモデルは、同じ実行の `build-dictionary` ジョブが組み立てた辞書を、その成果物から取り出し、ディレクトリから読んで学習します。UniDic CWJ や UniDic CSJ を埋め込むビルドは行いません。モデルのバイト列は、ランナーが作ったものです。ほかの端末で作ったものと同じになるとは約束しません。

`lindera-dependency` は、辞書クレートと同じように、それぞれのアーカイブを固定します。リリースがモデルごとの固定 `prebuilt-<辞書>.json` を書き（`scripts/write_dependency_model_pin.sh`）、公開したクレートを `embed-model-<辞書>` 付きでビルドすると、そのモデルのアーカイブをダウンロードして照合します。違いが 1 つあります。固定の無い辞書クレートは、辞書をソースからビルドします。モデルは build script の中では学習できないので、固定の無いビルド、つまりリポジトリからのビルドはすべて、[`LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE`](../getting_started/environment_variables.md#lindera_build_dependency_model_ipadic_file) が指すファイルを埋め込みます。

## Lindera のリリース

1. pull request でバージョンを上げ（`scripts/bump-up-version.sh <バージョン>`）、マージします。このスクリプトは、マニフェストと、バージョンだけで決まるドキュメントの行を書き換えます。そのあと、古いバージョンにまだ触れている行を一覧にします。先に、コードブロック・マニフェスト・ソースの中の行、続いて、ドキュメントの地の文の行です。前半を読み、バージョンに合わせて変わるべきだった行があれば、スクリプトに足します。地の文は、ふつう、あるバージョンで何が変わったかを述べたもので、そのまま残します。
2. 必要なら、`main` で `release.yml` を手動で実行します（`workflow_dispatch`）。この dry run は、リリースの全テストと全ビルドを実行し、成果物を集めて、欠けがないことを確かめます（`scripts/check_release_assets.sh`）。何も公開しません。Maven Central の secrets があれば、`lindera-java` の jar と `lindera-android` の AAR を Central Portal に上げ、検証を待って取り消します。変数 `NUGET_USER` があれば、nuget.org にログインします（下を参照）。
3. リリースのタグ（`v<バージョン>`）を打ちます。`release.yml` は次の順に進めます。どの手順も、前の手順が通ってから始まります。ただし、手順 9 のうち手順 8 を待つのは nuget.org と Go のモジュールだけで、ほかは手順 7 の後に始まります（[#1413](https://github.com/lindera/lindera/issues/1413)）。
   1. テストを実行し、すべての成果物をビルドします。辞書（上のとおりソースから）、`lindera-dependency` のモデル、CLI のバイナリ、C のライブラリのアーカイブ、`lindera-java` の JNI のライブラリ、6 つのアーカイブのライブラリを持つ `lindera-dotnet` のパッケージ、6 つの JNI のライブラリを持つ `lindera-java` の jar、4 つの ABI のネイティブライブラリを持つ `lindera-android` の AAR、wheel と sdist、gem、PIE のバイナリ、WASM のパッケージ、Node.js のバイナリです。また、プログラムを動かせる 5 つのターゲットで、そのターゲットのアーカイブで `lindera-go` の Go のプログラムを、`lindera-dotnet` のパッケージで .NET のプログラムを、`lindera-java` の jar で Java と Kotlin のプログラムを、ビルドしたばかりの IPADIC の辞書でビルドして実行します。バインディングごとに専用のジョブで確かめるので、確認が失敗しても、ビルドやほかのバインディングは止まらず、そのジョブだけを流し直せます（[#1671](https://github.com/lindera/lindera/issues/1671)）。
   2. リリースを下書きで作り、辞書、モデル、CLI のアーカイブを上げます。C のライブラリのアーカイブと PIE のバイナリは、これらと一緒に確かめ、手順 8 でほかのバインディングと一緒に上げます（[#1668](https://github.com/lindera/lindera/issues/1668)）。wheel、sdist、gem は PyPI と RubyGems にだけ上げます。
   3. リリースを公開します。辞書のアーカイブに公開の URL が付きます。
   4. アーカイブをもう一度ダウンロードし、各辞書クレートの `prebuilt.json` に、そのアーカイブの SHA-256 を書きます（`scripts/write_dictionary_pins.sh`）。`lindera-dependency` の `prebuilt-<辞書>.json` には、各モデルのアーカイブの SHA-256 を書きます（`scripts/write_dependency_model_pin.sh`）。
   5. `lindera-ipadic` を `embed-ipadic` 付きで、`lindera-dependency` を 4 つの `embed-model-<辞書>` 付きでビルドし、固定したアーカイブのダウンロードと照合が通ることを確かめます。固定が働かないクレートを公開しないためです。
   6. クレートを公開します。固定のファイル（`prebuilt.json`、`prebuilt-<辞書>.json`）は commit しないので、辞書クレートと `lindera-dependency` は `cargo publish --allow-dirty` で公開します。
   7. gem をインストールして、トークナイズを試します。gem は、公開したばかりのクレートでコンパイルされます。
   8. C のライブラリのアーカイブと、PIE のバイナリ（PIE はリリースから取ります）をリリースに上げ、リリースにすべての成果物が揃ったことを確かめます（ジョブ `release-binding-assets`）。
   9. PyPI、npm、RubyGems に公開します。パッケージ `Lindera` を nuget.org に公開し、そこから動かします。jar `dev.lindera:lindera` と AAR `dev.lindera:lindera-android` を Maven Central に上げ、jar をそこから動かします。Go のモジュールのタグ（`lindera-go/v<バージョン>`）を打ち、モジュールの proxy にそのバージョンを尋ね、proxy のモジュールと、リリースの C のライブラリのアーカイブと IPADIC の辞書で、Go のプログラムをビルドします（下を参照。[#1615](https://github.com/lindera/lindera/issues/1615)）。

失敗したジョブは、実行し直せます。レジストリにすでにあるバージョンは飛ばし、公開済みのリリースの成果物は置き換えません。実行し直した `release-binding-assets` は、リリースに無いファイルだけを上げます。

### Go のモジュール

Go のモジュール `github.com/lindera/lindera/lindera-go/v<major>` のバージョンは Lindera のバージョンで、そのバージョンはタグ `lindera-go/v<バージョン>` です（[#1540](https://github.com/lindera/lindera/issues/1540)）。モジュールの proxy とチェックサムのデータベースは、一度返したバージョンを持ち続けるので、このタグには次の決まりがあります。

- タグは、上の最後の手順で PyPI、npm、RubyGems と一緒に、`release.yml` のジョブ `publish-lindera-go` が、リリースの commit に打ちます（`scripts/tag_lindera_go.sh`）。`make tag` が打つのは `v<バージョン>` だけです。モジュールのタグは手で打たず、テストやビルドがまだ失敗しうるリリースの前にも打ちません。
- モジュールのタグは、動かすことも消すこともしません。スクリプトは、タグがすでにリリースの commit にあれば何もしないので、ジョブは実行し直せます。タグが別の commit にあれば失敗します。
- 問題のあるバージョンは、後のバージョンの `go.mod` の `retract` の指示で取り下げます。go コマンドは、そのバージョンを使う人にそれを示します。
- `lindera-go` だけの修正も、Lindera のパッチバージョンとしてリリースします。モジュールに独自のバージョンはありません。
- Lindera のメジャーバージョンが上がると、モジュールのパスも変わります（`/v8`）。`scripts/bump-up-version.sh` が、`go.mod`、import、ページのパスを書き換えます。

タグから 5 分のうちに proxy がそのバージョンを返さなければ、ジョブは警告を出して、Go のプログラムの確認を飛ばします。タグはもう公開されているからです。後でそのバージョンを求めれば（ジョブが求めるのと同じ `https://proxy.golang.org/github.com/lindera/lindera/lindera-go/v<major>/@v/v<バージョン>.info`）、proxy がそれを取りに行きます。

### NuGet のパッケージ

nuget.org の .NET のパッケージ `Lindera` のバージョンは Lindera のバージョンで、パッケージは、リリースの 6 つのアーカイブの C の API のライブラリを、`runtimes/<rid>/native/` に持ちます（[#1541](https://github.com/lindera/lindera/issues/1541)）。

- `release.yml` のジョブ `package-lindera-dotnet` が、アーカイブからパッケージを作り（`scripts/pack_lindera_dotnet.sh`）、6 つのライブラリがあることを確かめます。続いてジョブ `check-lindera-dotnet` と `check-lindera-bindings-macos` が、プログラムを動かせる 5 つのターゲットで、専用のプロジェクトからリリースの IPADIC の辞書で動かします。
- ジョブ `publish-nuget` が、上の最後の手順で PyPI、npm、RubyGems と一緒に、nuget.org がそのジョブのためだけに出す鍵で、パッケージを公開します（Trusted Publishing）。secrets に鍵は置きません。続けて、nuget.org にそのバージョンを 1 分おきに 30 分のあいだ尋ね、nuget.org のパッケージを専用のプロジェクトから動かします。nuget.org がすでに持つバージョンは飛ばすので、ジョブは実行し直せます。30 分のうちに nuget.org がそのバージョンを返さなければ、警告を出してプログラムの確認を飛ばします。パッケージはもう公開されているからです。
- nuget.org のバージョンは消せず、unlist（検索から隠すが、番号を指定すれば取得できる）か deprecate しかできません。問題のあるバージョンは、直したバージョンを添えて deprecate し、Lindera のパッチバージョンで直します。パッケージに独自のバージョンはありません。
- `release.yml` の dry run（`workflow_dispatch`）はジョブ `try-nuget-login` を実行します。`publish-nuget` と同じように nuget.org にログインし、何も公開しないので、タグの前にポリシーと `NUGET_USER` を確かめられます。鍵でパッケージ `Lindera` を公開できるかは、公開しないと分かりません。`NUGET_USER` がなければ、そう知らせて何もしません。

最初の公開の前に、パッケージの持ち主が、nuget.org と GitHub で次のことを一度だけ行います。

1. パッケージを持つアカウントで nuget.org にサインインします。
2. Trusted Publishing のポリシーを足します。リポジトリの持ち主は `lindera`、リポジトリは `lindera`、ワークフローのファイルは `release.yml`（ファイル名だけ）で、environment は空にします。
3. リポジトリの変数 `NUGET_USER` を足し、そのアカウントの nuget.org のプロフィール名（メールアドレスではない）を入れます。
4. 必要なら、nuget.org に接頭辞 `Lindera` の予約を頼みます。ほかの人が、その接頭辞で始まる ID を公開できなくなります。

それまでは `publish-nuget` は失敗し、リリースのほかの手順は進みます。ポリシーを足した後に、ジョブを実行し直せます。

### Maven Central の jar と AAR

Maven Central の jar `dev.lindera:lindera` のバージョンは Lindera のバージョンで、jar は、6 つのターゲットの `lindera-java` の JNI のライブラリを、`dev/lindera/native/<os>-<arch>/` に持ちます（[#1542](https://github.com/lindera/lindera/issues/1542)）。

- ジョブ `build-lindera-java-native` が、6 つのターゲットの JNI のライブラリをビルドします（`scripts/build_lindera_java_library.sh`。Linux では glibc 2.34 以降で動くことを確かめます）。
- ジョブ `package-lindera-java` が、6 つのライブラリからリリースを作ります（`scripts/pack_lindera_java.sh`）。jar、そのソースと Javadoc の jar、POM を、Maven のリポジトリの形に並べ、jar に 6 つのライブラリがあることを確かめます。続いてジョブ `check-lindera-java` と `check-lindera-bindings-macos` が、プログラムを動かせる 5 つのターゲットで、Java と Kotlin の専用のプロジェクトから、リリースの IPADIC の辞書で jar を動かします。
- ジョブ `test-lindera-android` が、`lindera-android` のテストをエミュレーターで流し、`dev.lindera:lindera-android` のファイルを作ります（`scripts/package_lindera_android.sh`）。Android の 4 つの ABI のネイティブライブラリを持つ AAR、そのソースと Javadoc の jar、POM です（[#1678](https://github.com/lindera/lindera/issues/1678)）。AAR は、4 つのライブラリ、64 ビットのライブラリの 16 KB ページの境界、R8 の規則を確かめます（`scripts/check_lindera_android_aar.sh`）。
- ジョブ `publish-maven-central` が、上の最後の手順で PyPI、npm、RubyGems と一緒に、両方のファイルに署名し、1 つのデプロイとして Central Portal に上げます（`scripts/publish_lindera_java.sh`）。何もビルドし直しません。Central Portal がデプロイ（署名、チェックサム、POM）を検証して公開します。続けて、Maven Central に両方のそのバージョンを 1 分おきに 30 分のあいだ尋ね、Maven Central の jar を専用のプロジェクトから動かします。AAR は端末が要るので、ここでは動かしません。2 つのうち Maven Central がすでに持つものは飛ばすので、ジョブは実行し直せます。
- Maven Central のバージョンは消すことも変えることもできません。問題のあるバージョンは、Lindera のパッチバージョンで直します。どちらにも独自のバージョンはありません。
- `release.yml` の dry run（`workflow_dispatch`）はジョブ `try-maven-central` を実行します。リリースを、公開を待つデプロイ（`USER_MANAGED`）として上げ、検証を待って取り消すので、タグの前に署名と上げ方を確かめられます。secrets がなければ、そう知らせて何もしません。

最初の公開の前に、持ち主が次のことを一度だけ行います。

1. Central Portal（`https://central.sonatype.com`）にアカウントを作り、名前空間 `dev.lindera` を、求められる `lindera.dev` の TXT のレコードで確かめます。
2. Central Portal でユーザートークンを作り、リポジトリの secrets の `MAVEN_CENTRAL_USERNAME` と `MAVEN_CENTRAL_PASSWORD` に入れます。
3. 署名する PGP の鍵を作り、公開鍵を鍵サーバー（`keys.openpgp.org`）に公開し、秘密鍵（`gpg --armor --export-secret-keys`）とそのパスフレーズを、secrets の `MAVEN_GPG_PRIVATE_KEY` と `MAVEN_GPG_PASSPHRASE` に入れます。

それまでは `publish-maven-central` は失敗し、リリースのほかの手順は進みます。secrets を入れた後に、ジョブを実行し直せます。

RubyGems には API キーで公開します。リリースのときは、アカウントの多要素認証のレベルを「UI and gem signin」にしておきます。「UI and API」では `gem push` がワンタイムパスワードを求め、ジョブが失敗します。

タグの前に公開や固定をする手順はありません。辞書、そのソースのアーカイブ、辞書フォーマットを変えても、それだけのための手順は要らず、次のリリースで公開したクレートに入ります。
