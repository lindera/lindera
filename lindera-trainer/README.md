# lindera-trainer

CRF-based dictionary training for [Lindera](https://github.com/lindera/lindera).

This crate implements the training pipeline behind the `lindera dictionary train` and
`lindera dictionary export` commands:

```text
lindera dictionary train  →  trained model (.dat)  →  lindera dictionary export  →  dictionary source files  →  lindera dictionary build
```

It is normally consumed through the `lindera` facade crate with the `train`
feature enabled, which re-exports this crate as `lindera::dictionary::trainer`:

```toml
[dependencies]
lindera = { version = "7", features = ["train"] }
```

## License

MIT
