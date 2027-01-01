# Gate step of the number forms. Sourced by tools/gate.sh.
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "Uncertain forms: the generated file and its test are current"
python3 -I tools/gen_uncertain_rest.py --check
python3 -I tools/gen_capi_number_forms.py --check
cargo test --offline --locked $J -p ricemath-orbit-capi --test number_forms --test number_forms_generated
