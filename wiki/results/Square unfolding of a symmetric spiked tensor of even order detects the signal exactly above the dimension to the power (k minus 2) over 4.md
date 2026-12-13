---
type: result
summary: "In the symmetric spiked tensor model of even order k = 2q, the leading eigenvector of the square unfolding correlates with the lifted signal exactly when the signal-to-noise ratio exceeds the square root of q!/(k-1)! times d^((k-2)/4)."
rigor: proved
kind: theorem
provenance: published
source: "[[szwagier2026random]]"
locator: "Theorem 14"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Tensor unfolding]]", "[[Dimension tending to infinity]]"]
independent-of: [target, architecture, initialization, objective]
supports: ["[[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]]"]
review: draft
---

Let $T = \beta\, (v^\star)^{\otimes k} + Z$ be the [[Spiked tensor model|symmetric spiked tensor]] of even order $k = 2q$ in dimension $d$, whose noise $Z$ is the symmetrization of a tensor of independent standard normal entries times $\sqrt{k/d}/k!$. Unfold it into the square $d^q \times d^q$ matrix $\operatorname{Mat}_q(T)$, as in [[Tensor unfolding]], which is symmetric. Let $\hat v$ be the eigenvector of its largest eigenvalue, and write the signal-to-noise ratio as

$$\beta = \varrho\, \sqrt{\frac{q!}{(k-1)!}}\; d^{(k-2)/4} .$$

Then, almost surely as the [[Dimension tending to infinity|dimension tends to infinity]] at fixed $\varrho$,

$$\bigl\langle \hat v, \operatorname{vec}\bigl((v^\star)^{\otimes q}\bigr) \bigr\rangle^2 \to \begin{cases} 0 & \text{if } \varrho \le 1, \\ 1 - \varrho^{-2} & \text{if } \varrho > 1, \end{cases}$$

and the largest eigenvalue, divided by $\sqrt{q!/(k-1)!}\, d^{(k-2)/4}$, tends to $2$ if $\varrho \le 1$ and to $\varrho + \varrho^{-1}$ if $\varrho > 1$. Unfolding thus detects the lifted signal exactly above a constant times $d^{(k-2)/4}$, and its overlap tends to one when $\beta$ grows faster than $d^{(k-2)/4}$.

```quote
Our results confirm the open conjectures from Montanari and Richard (2014) and Hopkins et al. (2015) on symmetric spiked tensor unfolding: there is indeed a phase transition for partial recovery at $\lambda\asymp n^{(p-2)/4}$ [...] Writing $\tau\coloneqq\lambda/(\alpha_{p,q}\,n^{(p-2)/4})$ and $\hat{\tau}\coloneqq\hat{\lambda}/(\alpha_{p,q}\,n^{(p-2)/4})$, with $\alpha_{p,q}\coloneqq\sqrt{q!/(p-1)!}$, one has
```

```figure
id: square-unfolding-overlap
title: Squared overlap of the top eigenvector of the square unfolding with the lifted spike, against the signal strength *β*
about: The limit of Theorem 14 of Szwagier, Mai and Goulart for a symmetric spiked tensor of even order k = 2q in dimension d. Write ϱ = β / (√(q!/(k−1)!) d^((k−2)/4)): as d grows with ϱ fixed, the squared overlap of the top eigenvector of the square unfolding with the lifted spike tends to 1 − 1/ϱ² when ϱ > 1 and to 0 when ϱ ≤ 1. The curve is that limit, placed at the signal strength β that ϱ corresponds to for the order and the dimension that the controls set, with β from 1 to 10⁶ on a logarithmic scale. It is not a simulation.
x: signal strength *β* | 1 .. 1000000 | log
y: squared overlap | 0 .. 1
control: k | order *k* | 4, 6, 8 | 4
control: d | dimension *d* | 100, 1000, 10000 | 1000
let: scale = sqrt(gamma(k/2 + 1) / gamma(k)) * d^((k - 2)/4)
let: r = x / scale
series: limit of the squared overlap | if(r > 1, 1 - 1/r^2, 0)
rule: x = scale | the threshold, ϱ = 1
```

> [!notation]
> - $q$ — half the order of the tensor: the number of its axes that become the rows of the square unfolding.
> - $\hat v$ — the eigenvector of the largest eigenvalue of the square unfolding, a unit vector of $\mathbb{R}^{d^q}$.
> - $\operatorname{vec}$ — the vectorization of a tensor, the vector of its entries in the order of the rows of the unfolding.
> - $\varrho$ — the signal-to-noise ratio in units of the threshold $\sqrt{q!/(k-1)!}\, d^{(k-2)/4}$; the source writes it `\tau`.

## Remarks

- The source writes the order `p`, the dimension `n`, the signal-to-noise ratio `\lambda` and the constant `\alpha_{p,q}`. This note writes $k$, $d$ and $\beta$, as [[Spiked tensor model]] does.
- The noise is the one of the conjecture, symmetric, and not the tensor of independent entries of [[Every unfolding of an asymmetric spiked tensor detects the signal exactly above the dimension to the power (k minus 2) over 4]]. The order of the threshold is the same in both models; the constant $\sqrt{q!/(k-1)!}$, at most one, is particular to the symmetric one.
- The result is for even orders and the square unfolding. For the order $3$ that the conjecture names as its example, and for every odd order, the source conjectures the threshold and does not prove it (its Section 4 and Appendix E). It recovers the lifted signal $(v^\star)^{\otimes q}$; recovering $v^\star$ from it by a second unfolding is conjectured in its Appendix D.
