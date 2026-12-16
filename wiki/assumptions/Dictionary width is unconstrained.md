---
type: assumption
axis: regime
summary: The number of dictionary atoms is not constrained, so the cp-rank restriction is vacuous and the dictionary learning problem is convex in the code similarity matrix.
source: "[[dorrell2026optimality]]"
locator: "Section 3, Convex Reformulation; Appendix F"
review: draft
---

The dictionary has as many atoms as needed: for a dataset of $n$ datapoints the number of atoms $m$ satisfies $m \ge n(n+1)/2$, the bound on the completely positive rank of the code similarity matrix, so the dictionary learning objective can be reformulated as a convex problem in the code similarity matrix. In the appendix the source calls this the setting with no constraint on the number of neurons.

```quote
The cp-rank of an $N\times N$ matrix is bounded by $N(N+1)/2$ (Shaked-Monderer et al., 2013), so as long as $d_{z}\geq N(N+1)/2$ we can drop this and the optimisation is convex, ensuring local minima are global. Hence, in the unrealistic very wide setting, the dictionary learning problem can be reformulated as convex.
```

## Remarks

The source writes the number of datapoints as `N` and the number of dictionary atoms as `d_z`; this page writes $n$ and $m$. The source calls the setting "unrealistic" in the main text because determining membership of the completely positive cone is NP-hard, and says it is useful theoretically to study the wide-dictionary limit. Appendix F instead considers the structure of optima with no constraint on the number of neurons.
