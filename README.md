# BASIC Compiler (bcomp)

`bcomp` is a compiler for the BASIC programming language that generates LLVM Intermediate Representation (IR). This allows BASIC programs to be compiled and optimized using the LLVM toolchain, enabling high performance and portability.

## Features

- Parses a subset of the BASIC language
- Generates LLVM IR for further compilation or optimization
- Command-line interface for compiling `.bsc` files
- Easily extensible for more BASIC features

## Requirements

- Rust (for building the compiler)
- LLVM (for assembling and optimizing IR)

## Installation

```sh
git clone https://github.com/Hyphen325/bcomp.git
cd bcomp
cargo build --release
```

## Usage

```sh
./target/release/bcomp input.bsc -o output.ll
```

- `input.bsc`: Your BASIC source file
- `output.ll`: Generated LLVM IR file

## Example

Given a BASIC file `hello.bas`:

```basic
10 PRINT "Hello, world!"
20 END
```

Compile to LLVM IR:

```sh
./bcomp hello.bsc -o hello.ll
```

## Reference

This project references:

- [Lets make a Teeny Tiny compiler](https://austinhenley.com/blog/teenytinycompiler1.html)


## License

MIT License

## Contributing

Contributions are welcome! Please open issues or pull requests after reading CONTRIBUTING.md
