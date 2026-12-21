//! The crate's integration tests, one module per former test file, linked into one binary (spec
//! `testing/compiler-tests`, "One test binary per crate").

mod corpus_roundtrip;
mod grammar;
mod lexer;
mod parser;
