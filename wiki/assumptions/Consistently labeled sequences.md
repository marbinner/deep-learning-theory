---
type: assumption
summary: Two input sequences receive the same next-token label whenever their last tokens agree and the sequences agree up to permutation.
axis: target
source: "[[kajitsuka2025optimal]]"
locator: "Theorem 4.1, item 1"
review: draft
---

The training sequences are **consistently labeled**: two examples have the same label whenever their last tokens are equal and the two sequences are equal up to a permutation of their tokens.

```quote
$({\bm{X}}^{(1)},y^{(1)}),\dots,({\bm{X}}^{(N)},y^{(N)})$ are consistently labeled, in the sense that for any $i,j\in[N]$, we have $y^{(i)}=y^{(j)}$ if
[...]
${\bm{X}}_{:,n}^{(i)}={\bm{X}}_{:,n}^{(j)}\quad\text{and}\quad{\bm{X}}^{(i)}={\bm{X}}^{(j)}\text{ up to permutations}.$
```

## Remarks

- A transformer without positional encodings is permutation equivariant, so two examples that agree up to a permutation and have the same last token cannot receive different labels; the source states that the consistency assumption is necessary for memorization with this architecture (Section 4.2.1).
- This restricts the labelling, not the token values: two different permutations of the same tokens share a label when their last tokens agree.
