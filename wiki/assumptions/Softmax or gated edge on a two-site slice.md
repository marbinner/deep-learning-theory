---
type: assumption
summary: The recompute edge of a two-site slice is a two-key softmax or sigmoid-gated linear-attention edge with nonzero parameters, in the analysed coordinates.
axis: architecture
source: "[[kadu2026what]]"
locator: "Section 3, after Theorem 2"
review: draft
---

On a two-site [[Patching chart|patching chart]] the recompute edge is either a two-key softmax slice or a sigmoid-gated linear-attention slice with nonzero parameters, in the chosen coordinates of the chart.

```quote
For two-key softmax and sigmoid-gated linear-attention slices with nonzero parameters, no nonzero polynomial vanishes on the recompute arm (a separate lemma). Their blind spaces are zero at every finite degree, so $d^{*}=\infty$ for both.
```

## Remarks

The source proves the sigmoid case in Appendix B (Lemma 6) by showing that a polynomial relation between a coordinate and the sigmoid would make the exponential algebraic over the rational functions, which it is not; the two-key softmax has the same form after a shift, and a gated slice reduces to the sigmoid case. Both statements concern the analysed slice in the chosen coordinates (Remark 4).
