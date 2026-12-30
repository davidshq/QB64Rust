//! The crate's integration tests, one module per former test file, linked into one binary (spec
//! `testing/compiler-tests`, "One test binary per crate").

mod call_trace;
mod check;
mod cli;
mod consts_v45;
mod declarations;
mod dependencies;
mod editions;
mod encoding;
mod extensions;
mod format_oracle;
mod format_server;
mod frontend;
mod fuzz_regressions;
mod guide_transcripts;
mod inputs;
mod language_features;
mod modules;
mod mutate;
mod names;
mod numbers;
mod skill;
mod snippets;
mod source_order;
mod strings;
mod support;
mod tries;
mod unit_tests;
mod versioninfo;
mod wasm_target;
