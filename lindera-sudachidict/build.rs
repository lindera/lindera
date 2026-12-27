use std::error::Error;

use lindera_dictionary::assets::{ArchiveLayout, FetchParams, build_embedded_dictionary};

fn main() -> Result<(), Box<dyn Error>> {
    // The mirror's 0.1.0-20261015: SudachiDict 20261015 with Sudachi's own
    // char.def (sudachi.rs v0.7.0), read in Sudachi's format (#1388).
    let fetch_params = FetchParams {
        file_name: "sudachidict-0.1.0-20261015.tar.gz",
        input_dir: "sudachidict-0.1.0-20261015",
        archive_layout: ArchiveLayout::TopDirectory,
        src_subdir: None,
        output_dir: "lindera-sudachidict",
        dummy_input: "テスト,0,0,767,テスト,名詞,普通名詞,一般,*,*,*,テスト,テスト,*,A,*,*,*,*\n",
        download_urls: &["https://lindera.dev/sudachidict-0.1.0-20261015.tar.gz"],
        sha256: "fcf650c8eeb5a6f0359afba88367ec9e2b5b2e6d2077190f0c912bfd077a6407",
    };

    build_embedded_dictionary(cfg!(feature = "embed-sudachidict"), fetch_params)
}
