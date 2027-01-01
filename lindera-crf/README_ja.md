# lindera-crf: 純 Rust による条件付き確率場の実装

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera-crf.svg)](https://crates.io/crates/lindera-crf)

*lindera-crf* は [rucrf](https://github.com/daac-tools/rucrf) からフォークされたもので、条件付き確率場（CRF）の学習器と推定器を含みます。
このライブラリは以下をサポートしています:

- [x] 可変長エッジを持つラティス
- [x] L1、L2、Elastic Net 正則化
- [x] 学習時のマルチスレッド処理
- [x] rkyv によるゼロコピーデシリアライゼーション

## rucrf からの変更点

- **シリアライゼーションバックエンドの置換**: `bincode` から [`rkyv`](https://github.com/rkyv/rkyv) に切り替え、ゼロコピーデシリアライゼーションによりモデル読み込みの高速化を実現
- **Elastic Net 正則化**: L1 と L2 のペナルティを組み合わせた `Regularization::ElasticNet` を追加。`l1_ratio` パラメータで設定可能
- **デフォルトの正則化**: `Trainer::new` は L2 と `DEFAULT_LAMBDA`（1.0）で正則化する。MeCab の学習器のデフォルト `-c 1.0` と同じ目的関数。rucrf のデフォルトは L1 と 0.1
- **進捗の出力**: 反復の行を `argmin-observer-slog` ではなく `console::write_line` で学習のスレッドから書く。標準ストリームが一杯でも閉じていても panic しない
- **`console` feature**: `console::write_line` と、改行を付けない `console::write` を、`console` feature で、学習の依存なしに使える。この feature は `std` を有効にし、デフォルトの `train` feature に含まれる。`lindera-segmenter` と `lindera-cli` が自身のメッセージに使う。`alloc` だけのビルドは `no_std` のまま
- **Rust 2024 edition**: Rust 2024 edition に更新
- **依存関係の更新**: `argmin` (0.10 -> 0.11)、`argmin-math` (0.4 -> 0.5)、`hashbrown` (0.15 -> 0.17) を更新

## 使用例

```rust
use std::num::NonZeroU32;

use lindera_crf::{Edge, FeatureProvider, FeatureSet, Lattice, Model, Trainer};

// Train:
// 京(kyo) 都(to)
// 東(to) 京(kyo)
// 京(kei) 浜(hin)
// 京(kyo) の(no) 都(miyako)
//
// Test:
// 水(mizu) の(no) 都(miyako)
//
// 1-gram features:
// 京: 1, 都: 2, 東: 3, 浜: 4, の: 5, 水: 6
// 2-gram features:
// kyo: 1, to: 2, kei: 3, hin: 4, no: 5, miyako: 6, mizu: 7

let mut provider = FeatureProvider::new();
let label_京kyo = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(1).unwrap()],
    &[NonZeroU32::new(1)],
    &[NonZeroU32::new(1)],
))?;
let label_都to = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(2).unwrap()],
    &[NonZeroU32::new(2)],
    &[NonZeroU32::new(2)],
))?;
let label_東to = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(3).unwrap()],
    &[NonZeroU32::new(2)],
    &[NonZeroU32::new(2)],
))?;
let label_京kei = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(1).unwrap()],
    &[NonZeroU32::new(3)],
    &[NonZeroU32::new(3)],
))?;
let label_浜hin = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(4).unwrap()],
    &[NonZeroU32::new(4)],
    &[NonZeroU32::new(4)],
))?;
let label_のno = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(5).unwrap()],
    &[NonZeroU32::new(5)],
    &[NonZeroU32::new(5)],
))?;
let label_都miyako = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(2).unwrap()],
    &[NonZeroU32::new(6)],
    &[NonZeroU32::new(6)],
))?;
let label_水mizu = provider.add_feature_set(FeatureSet::new(
    &[NonZeroU32::new(6).unwrap()],
    &[NonZeroU32::new(7)],
    &[NonZeroU32::new(7)],
))?;

let mut lattices = vec![];

// 京都 (kyo to)
let mut lattice = Lattice::new(2)?;
lattice.add_edge(0, Edge::new(1, label_京kyo))?;
lattice.add_edge(1, Edge::new(2, label_都to))?;

lattice.add_edge(0, Edge::new(1, label_京kei))?;
lattice.add_edge(1, Edge::new(2, label_都miyako))?;

lattices.push(lattice);

// 東京 (to kyo)
let mut lattice = Lattice::new(2)?;
lattice.add_edge(0, Edge::new(1, label_東to))?;
lattice.add_edge(1, Edge::new(2, label_京kyo))?;

lattice.add_edge(1, Edge::new(2, label_京kei))?;

lattices.push(lattice);

// 京浜 (kei hin)
let mut lattice = Lattice::new(2)?;
lattice.add_edge(0, Edge::new(1, label_京kei))?;
lattice.add_edge(1, Edge::new(2, label_浜hin))?;

lattice.add_edge(0, Edge::new(1, label_京kyo))?;

lattices.push(lattice);

// 京の都 (kyo no miyako)
let mut lattice = Lattice::new(3)?;
lattice.add_edge(0, Edge::new(1, label_京kyo))?;
lattice.add_edge(1, Edge::new(2, label_のno))?;
lattice.add_edge(2, Edge::new(3, label_都miyako))?;

lattice.add_edge(0, Edge::new(1, label_京kei))?;
lattice.add_edge(2, Edge::new(3, label_都to))?;

lattices.push(lattice);

// Generates a model
let trainer = Trainer::new();
let model = trainer.train(&lattices, provider);

// 水の都 (mizu no miyako)
let mut lattice = Lattice::new(3)?;
lattice.add_edge(0, Edge::new(1, label_水mizu))?;
lattice.add_edge(1, Edge::new(2, label_のno))?;
lattice.add_edge(2, Edge::new(3, label_都to))?;
lattice.add_edge(2, Edge::new(3, label_都miyako))?;

let (path, _) = model.search_best_path(&lattice);

assert_eq!(vec![
    Edge::new(1, label_水mizu),
    Edge::new(2, label_のno),
    Edge::new(3, label_都miyako),
], path);
```

## ライセンス

[MIT ライセンス](https://github.com/lindera/lindera/blob/main/LICENSE)の下で公開されています。

## コントリビューション

[ガイドライン](https://lindera.github.io/lindera/ja/development/contributing.html)を参照してください。
