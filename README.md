# On Lisp: study guide

Section-by-section original notes for Paul Graham, *On Lisp: Advanced Techniques for Common Lisp*, Prentice Hall, 1993, ISBN 0-13-030552-9. See the [chapter index](CHAPTERS.md) and [author’s digital edition](https://www.paulgraham.com/onlisptext.html). The searchable reader is included; the private repository does not have a public Pages deployment.

## Read locally

Run `python3 -m http.server 8000` from the repository root and open http://localhost:8000. The reader loads rendering and highlighting libraries from CDNs; Markdown files are available directly.

## Run and test the labs

```sh
for lab in expansion search; do
  python3 examples/python/$lab.py
  python3 examples/python/$lab.py --test
  rustc --edition 2021 examples/rust/$lab.rs -o /tmp/onlisp-$lab
  /tmp/onlisp-$lab
  rustc --edition 2021 --test examples/rust/$lab.rs -o /tmp/onlisp-$lab-test
  /tmp/onlisp-$lab-test
done
```

The [license](LICENSE) covers this companion's original material, not the source book.
