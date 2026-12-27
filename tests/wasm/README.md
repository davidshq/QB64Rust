# The wasm slice list

`slice.list` names the console and window programs that run for the wasm target on the host (OpenSpec
change `wasm-console`; spec `testing/golden-corpus`, "The wasm slice list"). They are the short run on the host
after a change that can touch the wasm build: the compiler's crates, libqb's copy and its edits, the runner. The whole family runs in the suites VM
(`check wasm-verification --where vm`). There a window program runs in the VM's Microsoft Edge
(`tools\wasm\README.md`).

`rerun.list` is for a run between the two: `check wasm-rerun --where vm` runs the verification programs it names,
one name per line, for the wasm platform in the VM. It is empty in the repository. Fill it in the working tree
with what a change can touch, or with an earlier run's failures, and do not commit the names.

Each line is `verification/<name>` or `corpus/<group>/<name>`. Every program on the list must pass. The kinds the
spec names, and the programs that cover each:

| Kind | Programs |
|---|---|
| Numbers of each type | `v20_h_select`, `v20_b_result_types`, `v30_g_iif_min_max`, `v33_c12_system_float` (a `_FLOAT` to `SYSTEM`), corpus `slice/s01_literals` |
| Strings | `v20_c_string_edges`, `v30_b_using_strings`, `v22_b_funcs` |
| A file read and written | `v22_b_open`, `v38_b_file_dims`, `v30_j_field`; `GET` and `PUT` in turn: corpus `slice/s163_get_put_in_turn` |
| Standard input | `v22_e_input`, `v22_e_redo`, `v63_a6_line_input_crlf` |
| `ON ERROR` | `v63_e1_error_11_handler`, `v14_error_256` |
| A run-time error's exit status | `v02c_no_handler`, `v17_b_untrapped`; `SYSTEM 3`: `v33_c01_system_3` |
| `TIMER` | `v22_d_random`, `v59_a5_console_only` |
| `ON TIMER` | corpus `slice/s134_events_timer` |
| Unicode strings | `v88_c1_for_each_chars` (`FOR EACH` over a string's characters), `v88_d1_text_utf8` (the standard module `Text`); OpenSpec change `utf8-strings` |
| Shared records | `v98_i1_game` (sides, cities and armies that refer to each other); OpenSpec change `ref-type` |
| Unicode strings on the screen | `v89_b1_text_cells` |
| Window programs in a page | `v53_b_colours`, `v76_a1_title_readback` (a shown screen), `v31_b_images`, `v31_d_fonts`, `v82_j1_screen_pages`, `v82_b2_draw_aspect`; judged by their screen state: corpus `screen/c02_screen12_shapes`, `screen/c04_image_dest`, `screen/c05_inkey_keys` (keys) |

A window program runs in a headless browser (`tools\wasm\README.md`), so none opens a window on the screen. None
opens a network port: the target rejects the network words. No program of the slice plays sound in a page: the
only screen program that does is `screen/g12_game`, a whole game, too long for the slice.

## Running it

```text
set QB64RUST_EMSDK_ROOT=..\emsdk
python tools\legacy_tests\wasm_slice.py --qb64 target\debug\qb64rust.exe --jobs 4
```

`wasm_slice.py` splits the list by suite and runs `run_legacy_tests.py --platform wasm` once for each
(`tools\legacy_tests\README.md`, "The wasm target").
