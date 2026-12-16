---
type: result
summary: For two-key softmax and sigmoid-gated linear-attention recompute edges with nonzero parameters, no nonzero polynomial vanishes on the arm, so the blind space is zero at every finite degree and the onset degree is infinite.
rigor: proved
kind: lemma
provenance: published
source: "[[kadu2026what]]"
locator: "Section 3, after Theorem 2; Appendix B, Lemma 6"
assumes: ["[[Softmax or gated edge on a two-site slice]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Patching chart]]", "[[Blind space]]"]
about: ["[[Activation patching]]"]
review: draft
---

Under [[Softmax or gated edge on a two-site slice]], no nonzero polynomial vanishes on the recompute arm of the [[Patching chart|patching chart]] on an interval with nonempty interior. Consequently the [[Blind space|blind space]] of single-site patching is zero at every finite degree, and the onset degree is infinite for both a two-key softmax edge and a sigmoid-gated linear-attention edge.

```quote
For two-key softmax and sigmoid-gated linear-attention slices with nonzero parameters, no nonzero polynomial vanishes on the recompute arm (a separate lemma). Their blind spaces are zero at every finite degree, so $d^{*}=\infty$ for both.
```

## Proof

The source proves the sigmoid case in Appendix B (Lemma 6). A nonzero polynomial relation between one coordinate and the sigmoid of a linear function of the other would make the exponential algebraic over the rational functions, which it is not; clearing denominators gives a nontrivial real-analytic relation among exponential terms with polynomial coefficients, and letting the swept coordinate tend to the appropriate infinity forces a nonzero polynomial coefficient to tend to zero. A two-key softmax edge has the sigmoid form after a shift, and a gated linear-attention edge reduces to the same lemma because a polynomial relation would make the sigmoid algebraic over the rational functions.

## Remarks

The source writes the onset degree as `d^{*}`. The statement holds for the analysed slice in the chosen coordinates (Remark 4); the recurrence relation for an edge has no finite-degree polynomial blind space even though numerical fits on a bounded span can look small (Section 3 and Figure 2).
