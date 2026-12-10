---
type: assumption
summary: The target is a continuous function on sets of a fixed number of vectors in R^d that does not change under a permutation of the elements.
axis: target
source: "[[yarotsky2022universal]]"
locator: "Section 2.1 and Theorem 2.4"
implies: ["[[Permutation-invariant target]]"]
review: draft
---

The target is a continuous function on sets of a fixed number $N$ of vectors in $\mathbb{R}^d$, and it does not change under a permutation of the elements. The approximation is uniform on every compact set of inputs; no distribution on the inputs is assumed.

```quote
Also, as in this theorem, we will understand approximation in the sense of uniform approximation on compact sets, i.e. meaning that for any compact $K\subset V$ and any $\epsilon>0$ one can find an approximating map $\widehat{f}$ such that $|f(\mathbf{x})-\widehat{f}(\mathbf{x})|\leq\epsilon$ (or $\|f(\mathbf{x})-\widehat{f}(\mathbf{x})\|\leq\epsilon$ in the case of vector-valued $f$) for all $\mathbf{x}\in K$. [...] Let $V=\mathbb{R}^{N}\otimes\mathbb{R}^{M}$ and $f:V\to\mathbb{R}$ be a $S_{N}$-invariant continuous map. Then $f$ can be approximated by $S_{N}$-invariant expressions
```

> [!notation]
> - $N$ — the number of elements of a set.

## Remarks

- The source writes `M` for the dimension of a vector and `S_N` for the symmetric group on the elements; this wiki writes $d$ for the dimension of an input vector and $N$ for the number of elements.
- The condition is stronger than [[Permutation-invariant target]]: it adds continuity and fixes the number of elements. It does not restrict the elements to a compact set; the compact set is the part of the domain on which the approximation is uniform.
- A compact set of inputs is what makes a continuous function bounded and uniformly continuous there, so a uniform approximation can exist at all.
