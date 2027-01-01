# アーキテクチャ

## モジュール構成

```text
lindera-dictionary/src/
├── lib.rs               # パブリックAPI
├── dictionary.rs        # Dictionary, UserDictionary
├── builder.rs           # DictionaryBuilder
├── loader.rs            # DictionaryLoader trait, FSDictionaryLoader
├── viterbi.rs           # Lattice, Edge, Viterbiセグメンテーション
├── nbest.rs             # NBestGenerator, UniqueNBestGenerator (Forward-DP Backward-A*)
├── mode.rs              # Mode (Normal/Decompose), Penalty
├── error.rs             # LinderaError, LinderaErrorKind
├── assets.rs            # ダウンロードとファイル管理
├── macros.rs            # 辞書クレート共通の embedded_dictionary! マクロ
├── break_characters.rs  # BreakCharacters（未知語がまたがない文字）
├── space_penalty.rs     # SpacePenaltyConfig（空白の直後の語に足すコスト）
├── whitespace.rs        # WhitespaceClassifier（SPACE カテゴリによる空白の判定）
├── source_digest.rs     # ソースのダイジェスト（ビルドした辞書のキャッシュ用）
├── util.rs              # ファイルの読み込み・メモリマップ・書き込み
├── assets/              # リリースが公開したファイルの取得（build script 用）
├── builder/             # 辞書の各ファイルのビルダー
├── loader/              # 辞書の各ファイルのローダー
├── dictionary/
│   ├── character_definition.rs    # 文字種定義
│   ├── connection_cost_matrix.rs  # 連接コスト行列
│   ├── context_id_map.rs          # ContextIdMap（連接コストのコンテキストID再割り当て）
│   ├── lexicon_format.rs          # LexiconFormat（語彙のソースの行の形式。MeCab、Sudachi）
│   ├── prefix_dictionary.rs       # 前方一致辞書（crawdad トライをバイト列上で直接走査）
│   ├── unknown_dictionary.rs      # 未知語処理
│   ├── metadata.rs                # 辞書メタデータ
│   └── schema.rs                  # スキーマ定義
```

## 主要コンポーネント

### Dictionary / UserDictionary

コンパイル済み辞書データを保持する主要データ構造です。`Dictionary`は文字種定義、連接コスト行列、前方一致辞書（文字単位のダブル配列トライ）、および未知語辞書を含みます。システム辞書のトライはビルド時に`crawdad`で構築され、実行時は`dict.trie`のシリアライズ済みバイト列上を直接走査します（デシリアライズなしのゼロコピー。ロードは O(1) のヘッダ検査のみ）。`UserDictionary`を使用すると、システム辞書の上にカスタム語彙を追加できます。ユーザー辞書の前方一致検索は従来どおり rkyv アーカイブ内の`daachorse`オートマトンを使用します。

### DictionaryBuilder

ソースCSVファイルから辞書をビルドするためのFluent APIです。MeCab形式の辞書ソースを、実行時に使用されるバイナリ形式にコンパイルします。4つのビルドステージ（メタデータ、未知語辞書、前方一致辞書、連接コスト行列）は、wasm以外のターゲットではスコープ付きスレッド上で並行実行され、OSスレッドを持たないwasmでは逐次ビルドにフォールバックします。並行実行パスでは4ステージすべての作業データを同時に保持するため、ピークメモリ使用量が大きくなります。

### DictionaryLoader / FSDictionaryLoader

`DictionaryLoader`はコンパイル済み辞書を読み込むためのtraitです。`FSDictionaryLoader`はファイルシステムベースの実装で、ディレクトリから辞書ファイルを読み込みます。オプションでメモリマップドファイルをサポートします。

コンパイル済み辞書は、どの方法で読み込んでも、`Dictionary`の 1 つの非公開関数に行き着きます。この関数がファイル名を持ち、ほかのファイルを読む前に[フォーマットバージョン](#辞書フォーマットバージョン)を検査します。`Dictionary::load_from_path`はディレクトリのファイルを、`Dictionary::load_from_bytes`は呼び出し側がメモリに持つ中身を、この関数に渡します。

ダウンロードやコピーが途中で止まったときのように、途中で切れたファイルがあると、その名前を示すエラーになります。例は `dict.vals is cut or damaged: it has 196063 entries, but dict.valsidx counts 392126` です（[#1768](https://github.com/lindera/lindera/issues/1768)）。`metadata.json`、`char_def.bin`、`unk.bin` は全体をデコードし、`dict.trie` と `matrix.mtx` は先頭に大きさを持ちます。残りの 4 つのファイルは大きさを持たないので、`PrefixDictionary::load` が互いに照らします。`dict.valsidx` の最後の値は `dict.vals` のエントリの数で、`dict.wordsidx` の最後の値は `dict.words` の末尾ちょうどで終わる記録を指します。この検査は、辞書がどれだけ大きくても、ファイルの末尾の数バイトしか読みません。そのため、メモリマップした辞書の読み込みは、検査の無いときと同じ速さです。1 バイトだけ化けた場合のように、ファイルの大きさが変わらない壊れは見つけられません。

### 埋め込み辞書マクロ

`embedded_dictionary!`マクロ（`lindera-dictionary/src/macros.rs`、`#[macro_export]`）は、各辞書クレートがコンパイル済み辞書をバイナリに埋め込むために必要なボイラープレートを生成します。具体的には、`include_bytes!`で埋め込んだファイルを`Dictionary::load_from_bytes`に渡す`load()`関数と、`DictionaryLoader`を実装するローダー構造体です。`lindera-ipadic`をはじめ、どの辞書クレートの`embedded.rs`も、読み込みロジックを重複実装する代わりにこのマクロを呼び出します。

### Viterbi (Lattice, Edge)

入力テキストから候補トークンのラティスを構築し、Viterbiアルゴリズムを使用して最適なセグメンテーションパスを探索します。ラティス内の各`Edge`は、関連するコスト（単語コスト + 連接コスト）を持つ候補トークンを表します。

### NBestGenerator

Forward-DP Backward-A*アルゴリズムを使用してN-bestセグメンテーションパスを生成します。これにより、アプリケーションは単一の最適パスを超えた代替セグメンテーションを検討できます。

### UniqueNBestGenerator

区切り（単語境界の並び）の異なる N-best を生成します。区切りごとに最もコストの低いパスを、コストの昇順に返します。unique な N-best（`unique`、`--nbest-unique`）はこれを使います。1 つの区切りには、各単語の辞書エントリの選び方の数だけパスがあり、短い行でも数百万本になることがあります。そのため、パスではなく単語境界の並びの末尾部分を単位に、後ろ向きに探索します。1 つの探索ノードが 1 つの範囲の候補をすべてまとめて持ち、そのコストは正確なので、各区切りはちょうど 1 回現れ、処理量はパスの数ではなく、結果の数と行の長さに比例します。1 件目は 1-best のパスで、同じ表層・同じ文脈 ID・同じコストのエントリは、1-best と同じく、どの結果でも CSV の先の行になります。

### Mode

トークナイゼーションの動作を制御します：

- **Normal**: 最適なViterbiパスを使用した標準的なトークナイゼーション
- **Decompose**: 設定可能な`Penalty`閾値に基づいて複合名詞をさらに分割

### 辞書フォーマットバージョン

ビルド済み辞書ディレクトリは、自身が書かれたオンディスクレイアウトを `metadata.json` の `format_version` として記録します。値は `DictionaryBuilder::build_metadata` が `DICTIONARY_FORMAT_VERSION`（`lindera-dictionary/src/dictionary/metadata.rs`）から刻印します。いま何を書いたのかを正しく主張できるのはビルダだけなので、**ソース** `metadata.json` 側の値は無視されます。辞書ディレクトリのロード時には記録されたバージョンを検証し、一致しなければ対処方法を含むエラーを返します。

この検証が重要なのは、自前のヘッダを持たない成果物があるためです。`dict.vals`・`dict.words` は生の配列なので、古いレイアウトの辞書でも長さが辻褄の合う範囲なら**エラーにならず異常な値として解釈されます**。各辞書クレートに手書きでチェックインされている**ソース** `metadata.json` はビルドの**入力**を記述するもので、`format_version` を持たず、フォーマット検証の対象にもなりません。

`build_metadata` は同じやり方で、その辞書をビルドした Lindera のバージョンを `lindera_version` として刻印します。ロード時には検証しません。`lindera dictionary list` が表示し、`lindera dictionary download` は CLI のバージョンと違うときに辞書を再ダウンロードします。v7.0.0 より前にビルドした辞書にはありません。

ビルド済み成果物のバイト列が変わる変更では必ず `DICTIONARY_FORMAT_VERSION` を上げてください。シリアライズ形式をそのまま書き出している依存クレートの更新（`dict.trie` の `crawdad`、`char_def.bin` / `unk.bin` の `rkyv`、ユーザー辞書 `.bin` 内の `daachorse`）も対象で、本クレートのコードが 1 行も変わらないため見落としやすい箇所です。ビルドキャッシュがフォーマットバージョンをキーに含めているのは、まさにこのためです。

現在のフォーマットバージョンは 3 です。バージョン 2（v6.0.0）では、システム前方一致辞書のバイト単位 daachorse Aho-Corasick オートマトン（`dict.da`）が、文字単位のダブル配列トライ（`dict.trie`）と `u32` の累積和インデックス（`dict.valsidx`）に置き換えられました。バージョン 3（v7.0.0）では、`char_def.bin` の各行に、コードポイントの既定カテゴリを先頭に、残りのカテゴリをカテゴリ ID 順に並べます。MeCab と同じく未知語は既定カテゴリだけから作るためで、バージョン 2 の行を読むと既定カテゴリを黙って取り違えます。バージョン 3 には、それより前の 7.0.0 でのビルダーの出力の変更も含まれます（[v6 から v7 への移行](../migration_v6_to_v7.md) を参照）。後の 7.0.0 での変更も 1 つ含まれます。`char_def.bin` に `char.def` の形式と、Sudachi の形式では各行のフラグを記録するようにした変更で（[#1388](https://github.com/lindera/lindera/issues/1388)）、バージョン 3 を読むリリースを出す前に行いました。バージョン 2 以前の辞書はロード時に対処方法を含むエラーで拒否されます。ユーザー辞書の `.bin` は**この変更**の影響を受けませんが、`daachorse` によって書き出されているため `daachorse` の更新では無効化されます。上記のリストに `daachorse` が含まれているのはそのためです。

### コンテキストIDリマッピング

辞書メタデータ（`lindera-dictionary/src/dictionary/metadata.rs`）は、`connection_id_mapping: bool`フラグとオプションの`context_id_map: Option<ContextIdMap>`を持ちます。辞書クレート（例: `lindera-unidic`）が`connection_id_mapping`を有効にすると、`DictionaryBuilder`はビルド時にアクセス頻度に基づいて連接行列の左右コンテキストIDを再割り当てし、頻繁に使用される連接コストのセルが近くに集まるようにしてキャッシュ局所性を高めます。`DictionaryBuilder::with_context_id_freq`は、IDのランク付けに使用するバンドル済み頻度ヒストグラムを（任意で）アタッチするためのメソッドで、再割り当て自体は`lindera-dictionary/src/builder/context_id_remap.rs`で計算されます。`ContextIdMap`（`lindera-dictionary/src/dictionary/context_id_map.rs`）は結果として得られる`left`/`right`の置換を保持し、同じマッピングを後から再適用できるようにビルド済みの`metadata.json`に永続化されます。ユーザー辞書は常に元の（再割り当てされていない）ID空間でコンパイルされるため、`UserDictionary::remap_context_ids`（`lindera-dictionary/src/dictionary.rs`）は永続化された`ContextIdMap`を使って、ユーザー辞書のコンテキストIDを、それが紐付くシステム辞書と同じ空間に再割り当てします。この再割り当ては全単射（bijective）な付け替えであるため、トークナイゼーションの出力は変わらず、ルックアップの局所性のみが変化します。

### 学習

CRFベースの辞書学習パイプラインは、本クレートのランタイム型の上に構築された独立クレート `lindera-trainer` に含まれます。詳細は学習パイプラインのドキュメントを参照してください。

## Featureフラグ

| Feature | 説明 | デフォルト |
| --------- | ------ | ----------- |
| `mmap` | ファイルシステム辞書読み込みのためのメモリマップドファイルサポート（トライ・単語リストファイル・接続コスト行列はいずれもマップしたバイト列上で直接参照され、遅延読み込みされる。ロード時に全体展開されるコンポーネントはない） | Yes |
| `build_rs` | 辞書ソースのHTTPダウンロード | No |
| `ctxfreq` | 実験的機能: 連接行列のアクセス頻度プロファイリングを計測し、コンテキストID頻度リマップの構築に使用 | No |
