# ビルド

このページでは、ソースファイルから UniDic 辞書をビルドする方法を説明します。

## システム辞書のビルド

国立国語研究所が配布する UniDic 2.1.2 のソースのパッケージをダウンロードし、辞書をビルドします:

```shell
% curl -L -o /tmp/unidic-mecab-2.1.2_src.zip "https://clrd.ninjal.ac.jp/unidic_archive/cwj/2.1.2/unidic-mecab-2.1.2_src.zip"
% shasum -a 256 /tmp/unidic-mecab-2.1.2_src.zip
6cce98269214ce7de6159f61a25ffc5b436375c098cc86d6aa98c0605cbf90d4  /tmp/unidic-mecab-2.1.2_src.zip
% unzip /tmp/unidic-mecab-2.1.2_src.zip -d /tmp

% lindera dictionary build \
  --src /tmp/unidic-mecab-2.1.2_src \
  --dest /tmp/lindera-unidic-2.1.2 \
  --metadata ./lindera-unidic/metadata.json \
  --context-id-freq ./lindera-unidic/context_id_freq.txt
```

> [!TIP]
> `lindera-unidic/metadata.json` は `connection_id_mapping: true` を設定しているため、ビルダーは
> 連接コスト行列の文脈 ID を使用頻度順に付け替え、連接コスト参照時のキャッシュ局所性を改善します。
> `--context-id-freq` / `-f` に同梱の `context_id_freq.txt` ヒストグラムを渡すことで、この付け替えに
> 実際のコーパス頻度データを与えて ID をランク付けできます。このフラグを省略してもビルドは失敗しませんが、
> 精度の低いエントリ数ベースのフォールバックに切り替わり、標準エラーに次の警告を出します：
>
> ```text
> [WARN  lindera_dictionary::builder::context_id_remap] connection_id_mapping is enabled but no context-id frequency file was found; falling back to the entry-count proxy, which measured ~0% improvement. Bundle a corpus-derived histogram (see the ctxfreq_dump example) for the real gain.
> ```
>
> いずれの場合もトークン化の結果には影響しません -- この付け替えはコストを保つ全単射な再ラベル付けであり、
> ビルド時の最適化のみに関わるものであって正確性には影響しません。

## ユーザー辞書のビルド

CSV ファイルからユーザー辞書をビルドします:

```shell
% lindera dictionary build \
  --src ./resources/user_dict/unidic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-unidic/metadata.json \
  --user
```

ユーザー辞書フォーマットの詳細については、[辞書フォーマット](./dictionary_format.md)を参照してください。

## バイナリへの埋め込み

UniDic 辞書をバイナリに直接埋め込むには、以下のようにビルドします:

```shell
cargo build --features=embed-unidic
```

これにより、外部辞書ファイルなしで `embedded://unidic` を辞書パスとして使用できるようになります。
