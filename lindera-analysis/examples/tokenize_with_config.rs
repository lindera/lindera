use lindera_segmenter::LinderaResult;

fn main() -> LinderaResult<()> {
    #[cfg(feature = "embed-ipadic")]
    {
        use std::path::PathBuf;

        use lindera_analysis::tokenizer::TokenizerBuilder;

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("lindera.yml");

        let builder = TokenizerBuilder::from_file(&path)?;

        let tokenizer = builder.build()?;

        let text = "Ｌｉｎｄｅｒａは形態素解析ｴﾝｼﾞﾝです。ユーザー辞書も利用可能です。".to_string();
        println!("text: {text}");

        let tokens = tokenizer.tokenize(&text)?;

        for mut token in tokens {
            let details = token.details().join(",");
            println!(
                "token: {:?}, start: {:?}, end: {:?}, details: {}",
                token.surface, token.byte_start, token.byte_end, details
            );
        }
    }

    #[cfg(not(feature = "embed-ipadic"))]
    {
        eprintln!("This example requires the 'embed-ipadic' feature to be enabled.");
        eprintln!("Run with: cargo run --features embed-ipadic --example tokenize_with_config");
    }

    Ok(())
}
