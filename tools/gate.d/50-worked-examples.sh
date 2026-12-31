# The worked examples of docs/pages/examples.md: the Rust and Python blocks print the text of each example (tools/check_examples.py).
nice -n 10 cargo build -j 2 --offline --locked -q -p ricemath-edl-capi
python3 -I tools/check_examples.py --self-test
python3 -I tools/check_examples.py
