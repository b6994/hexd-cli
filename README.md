# hexd-cli

A small hex dump viewer written with the Rust standard library. Each line shows
a zero padded offset, the bytes as hex pairs grouped every eight columns, and an
ASCII gutter where unprintable bytes become dots. It is handy for eyeballing
webhook payload bodies saved to disk before they go through a parser.

```
cargo run --quiet -- payload.bin --width 16
```

`--width` accepts 1 through 64 and defaults to 16. Exit code is 0 on success and
2 when the arguments are wrong or the file cannot be read.

Source: https://github.com/b6994/hexd-cli
