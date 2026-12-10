---
type: assumption
summary: "The cumulative coherence of the reference dictionary at the sparsity level of the signals is at most one quarter, so no atom overlaps a group of that many others too much."
axis: data
source: "[[gribonval2015sparse]]"
locator: "Section III-A, assumption (17) of Theorem 1"
assumes: ["[[Sparse signals from a reference dictionary]]"]
review: draft
---

The [[Cumulative coherence|cumulative coherence]] of the reference dictionary $\mathbf{D}^{o}$ at the sparsity level $k$ of the signals is bounded,

$$\mu_k(\mathbf{D}^{o}) \le 1/4,$$

and the sparsity itself is small enough relative to the dimensions and the spectral norm of the dictionary, $k \le p / \big(16(\lVert \mathbf{D}^{o} \rVert_2 + 1)^2\big)$. The bound on the coherence is the condition on the dictionary that Theorem 1 of the source states; the bound on $k$ is its second assumption, stated with it.

```quote
Coherence and sparsity level: consider $\mathbf{D}^{o}\in\mathcal{D}$ and $k$ such that

$\displaystyle\mu_{k}(\mathbf{D}^{o})$
$\displaystyle\leqslant$
$\displaystyle 1/4$

(17)

$\displaystyle k$
$\displaystyle\leqslant$
$\displaystyle\frac{p}{16(\triple\mathbf{D}^{o}\triple_{2}+1)^{2}}.$
```

## Remarks

- The source notes that a bound on cumulative coherence implies the exact recovery condition (irrepresentability), but is "a stronger requirement" than imposing the weaker restricted isometry property directly; it leaves open an analysis that replaces this assumption by one on the lower restricted isometry constant.
- The source also notes that the coefficient condition of Theorem 1 confines the overcompleteness of the dictionary to $p \lesssim m^2$, which it calls likely an artifact of the coherence-based proof.