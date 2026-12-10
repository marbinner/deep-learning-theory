---
type: result
summary: For input dimension at least L times the width, a deep rectified network with L equal-width layers has strictly fewer linear regions at most than a one-hidden-layer network of total width L times that width.
rigor: proved
kind: corollary
provenance: published
source: "[[serra2018bounding]]"
locator: "Corollary 3"
assumes: ["[[Rectified linear activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear regions of ReLU networks]]"]
uses: ["[[Linear region]]", "[[The number of linear regions of a rectified network is at most a product of binomials]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $R(d, m_1, \ldots, m_L)$ be the maximal number of [[Linear region|linear regions]] of a [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation, input dimension $d$ and hidden widths $m_1, \ldots, m_L$. For $L \ge 2$, $m \ge 1$ and $d \ge Lm$,

$$R(d, \underbrace{m, \ldots, m}_{L}) < R(d, Lm),$$

and $\lim_{L \to \infty} R(d, m, \ldots, m) / R(d, Lm) = 0$: a deep network can have strictly fewer regions than a shallow one of the same total width, and the gap grows without bound as the depth grows.

```quote
More precisely, we compare a deep network with $L$ layers of equal width $n$ and a shallow network with one layer of width $Ln$. Denote the exact maximal number of regions by $R(n_{0},n_{1},\ldots,n_{L})$, where $n_{0}$ is the input dimension and $n_{1},\ldots,n_{L}$ are the widths of layers 1 through $L$ of the network. [...] Let $L\geq 2$, $n\geq 1$, and $n_{0}\geq Ln$. Then

$\displaystyle R(n_{0},\underbrace{n,\ldots,n}_{\text{$L$ times}})<R(n_{0},Ln)$

Moreover, $\lim_{L\to\infty}\frac{R(n_{0},n,\ldots,n)}{R(n_{0},Ln)}=0$.
```

## Proof

The source derives it in Appendix A from [[The number of linear regions of a rectified network is at most a product of binomials]]: for $d \ge Lm$ the upper bound on the deep network plateaus at a value below the exact count of the shallow network of width $Lm$, because the index set of that bound limits each $j_l$ by the widths of the earlier layers and the deep network's bound cannot reach the shallow one's.

## Remarks

- The source writes the input dimension as `n_0` and the width as `n`; this wiki writes the input dimension as $d$ and the width as $m$.
- This is the complement of the picture in [[Linear regions of a folded rectifier network grow exponentially in depth]]: there the input dimension is constant and the depth grows, so the deep network has more regions; here the input dimension is large relative to the width, and the deep network has fewer. [[serra2018bounding]] call their work a complement to prior work on the maximal number of regions, in particular to the deep network of [[montufar2014number]] (Section 1).
- The statement is about the maximum over the parameters, not about a typical network; [[hanin2019complexity]] shows that at initialization the expected count along a line grows linearly in the number of neurons whatever the depth.
- The ratio tending to zero is a statement about the maxima $R$, not about a particular pair of networks.