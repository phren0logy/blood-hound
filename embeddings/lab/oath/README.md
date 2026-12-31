# Which token IDs count as punctuation?

Run from the workspace root. The [tokenizer](../../embeddings/late.blood)
tests these IDs when deciding which document positions to retain.
The [frozen policy](policy.blood) uses printable ASCII punctuation ranges
relative to the first printable non-space byte, 33. The [proof](punctuation.proof)
checks that both programs return normally and agree for all unsigned 64-bit
IDs. Oath translates both comparisons to the same branch tree.
[The arithmetic](ranges.proof) establishes the machine word bound and
normal return on every branch. The [control](digit.blood) incorrectly
extends the first range to include the digit zero (ID 15).

To replay the historical Blood 0.0.27 proof, use [Blood Oath 0.7.5](https://github.com/komplexkonjugat/blood-oath/releases/tag/v0.7.5)
on x86-64 Linux. Confirm the embedded compiler is Blood 0.0.27 and
the proof reports BIR 33. The earlier 0.7.4 run used BIR 32. Both runs
use policy blob `b3880a21` from 391ead8. The reference hashes differ
between translations. Never substitute a newly computed hash for the
reviewed one. Keep sources unchanged through replay.
The historical 0.7.4 reference hash was
`86d0e119cfeca789956247ed161ac81c4c3d0e7042d6f777286c60eb9e60fb2c`.

```sh
set -e
o="$HOME/.local/share/blood-oath-0.7.5/bin/blood-oath"
d=$(mktemp -d /tmp/blood-oath.XXXXXXXX)
echo "$d"
ref=lab/oath/policy.blood
pin=5c3064d3407b750deab60c7f6d474c81cb82e0f34a049c1593c1863b93d46e13
blood --version
"$o" --version
test "$("$o" pin "$ref" punctuation --hash-only)" = "$pin"
"$o" prove . punctuation --oath "$ref" --expect-oath "$pin" --proof lab/oath/punctuation.proof --out "$d/check.ogp"
"$o" replay . punctuation "$d/check.ogp" --oath "$ref" --expect-oath "$pin"
"$o" prove lab/oath/digit.blood punctuation --oath "$ref" --expect-oath "$pin" --proof lab/oath/punctuation.proof --counterexample 15 --out "$d/bad.ocv" && exit 3 || test "$?" = 1
"$o" replay lab/oath/digit.blood punctuation "$d/bad.ocv" --oath "$ref" --expect-oath "$pin" && exit 3 || test "$?" = 1
```

Require two `PROVED` results followed by two `REFUTED` results with exit
1 at ID 15, expected 0 and observed 1. An error or `UNKNOWN` leaves
the check open. Keep the evidence in the temporary directory outside Git.
Review any policy change independently before replacing its pin.

## Matrix and index checks

From the same root, run `"$o" goals . element_count --safety`. Repeat
with `validate`, `Matrix.row`, `row_slice`, `check_selection`, `token_rows`
and `project`. Each returned `UNKNOWN` at f152ee5. These read-only checks
look for unsafe operations. They do not compare results with a reference
implementation. See [the open operations](../../CLAIMS.md#inconclusive--matrix-and-index-safety).
