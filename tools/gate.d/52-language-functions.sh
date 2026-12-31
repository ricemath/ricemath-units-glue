step "Language parity: each language has each C function, or a gap line, or a reason"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo build --offline --locked $J --quiet --release -p ricemath-units-glue-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_units_glue_capi.so
