#!/usr/bin/env bash
set -u
SRC="$(cd "$(dirname "$0")/../../.." && pwd)"
OUT="$SRC/docs/reports/linux-compatibility-evidence"
WORK="$HOME/lfz-verify"
mkdir -p "$OUT"
rm -rf "$WORK"
mkdir -p "$WORK"
cd "$SRC"
tar --exclude=./target --exclude=./.git --exclude=./Temp --exclude=./dist -cf - . | tar -xf - -C "$WORK"
cd "$WORK"

{
  echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  uname -a
  cat /etc/os-release
  "$HOME/.cargo/bin/rustc" --version
  "$HOME/.cargo/bin/cargo" --version
} > "$OUT/environment.txt" 2>&1

"$HOME/.cargo/bin/cargo" build --release > "$OUT/build.log" 2>&1
echo "BUILD_EXIT=$?" >> "$OUT/build.log"

"$HOME/.cargo/bin/cargo" test --release --no-fail-fast > "$OUT/cargo-test.log" 2>&1
echo "TEST_EXIT=$?" >> "$OUT/cargo-test.log"
grep -E 'test result:' "$OUT/cargo-test.log" > "$OUT/cargo-test-summary.txt" 2>&1

./target/release/lfz test > "$OUT/blackbox.log" 2>&1
echo "BLACKBOX_EXIT=$?" >> "$OUT/blackbox.log"
grep -c '^PASS' "$OUT/blackbox.log" > "$OUT/blackbox-pass-count.txt" 2>&1
tail -2 "$OUT/blackbox.log" >> "$OUT/blackbox-pass-count.txt"

./target/release/lfz run app/sortviz.lfz > "$OUT/sortviz.log" 2>&1
echo "SORTVIZ_EXIT=$?" >> "$OUT/sortviz.log"

mkdir -p "$WORK/probes"
printf '#42\nprint("你好，LFZ Linux 🙂")\nlet xs = range(1, 6) |> map((x) => x * x) |> sum()\nprint("sum=${xs}")\n' > "$WORK/probes/hello.lfz"
printf '#42\nwriteFile("probe-out.txt", "第一行\\n第二行\\n")\nprint(readFile("probe-out.txt"))\n' > "$WORK/probes/io.lfz"
printf '#42\nfn square(x) => x * x\nexport square\n' > "$WORK/probes/lib.lfz"
printf '#42\nimport lib from "./lib.lfz"\nprint(lib.square(7))\n' > "$WORK/probes/modmain.lfz"
printf '#42\nexec(["/bin/echo","hi"],1000,100)\n' > "$WORK/probes/exec.lfz"
printf '#42\nhttpRequest("GET","http://127.0.0.1:1/",[],"",2000,4096)\n' > "$WORK/probes/http.lfz"

cd "$WORK/probes"
{
  echo "### version"; "$WORK/target/release/lfz" --version; echo "exit=$?"
  echo "### hello"; "$WORK/target/release/lfz" run hello.lfz; echo "exit=$?"
  echo "### io"; "$WORK/target/release/lfz" run io.lfz; echo "exit=$?"
  echo "### module"; "$WORK/target/release/lfz" run modmain.lfz; echo "exit=$?"
  echo "### check"; "$WORK/target/release/lfz" check hello.lfz --json; echo "exit=$?"
  echo "### repl(pipe)"; printf '1+2\nlet x=5\nx*2\n' | "$WORK/target/release/lfz" repl; echo "exit=$?"
  echo "### exec-no-flag"; "$WORK/target/release/lfz" run exec.lfz --json; echo "exit=$?"
  echo "### exec-with-flag"; "$WORK/target/release/lfz" run exec.lfz --allow-process --json; echo "exit=$?"
  echo "### http-no-flag"; "$WORK/target/release/lfz" run http.lfz --json; echo "exit=$?"
  echo "### http-with-flag"; "$WORK/target/release/lfz" run http.lfz --allow-http --json; echo "exit=$?"
} > "$OUT/probes.log" 2>&1

cd "$WORK"
python3 -B app/verify_jsonflow.py --lfz target/release/lfz --output Temp/linux-jsonflow.json > "$OUT/app-jsonflow.log" 2>&1
echo "JSONFLOW_EXIT=$?" >> "$OUT/app-jsonflow.log"

sha256sum target/release/lfz > "$OUT/binary-sha256.txt" 2>&1
wc -l "$OUT"/*.log > "$OUT/log-sizes.txt" 2>&1
echo DONE
