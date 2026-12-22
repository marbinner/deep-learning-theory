---
type: assumption
summary: "The best linear prediction of the label is not zero, and what it leaves over has a high moment at most a constant times the size of the linear part."
axis: target
source: "[[rawal2026theory]]"
locator: "Corollary 4.4, Section 4.3"
review: draft
---

The label $y$ has $\mathbb{E}[y x] \ne 0$. Write $y = w_\star^\top x + y_\perp$ with $w_\star = \Sigma^{-1} \mathbb{E}[y x]$, the best linear prediction and what is left. For the number $q$ of the moment bound on the inputs and a constant $C$,

$$\bigl( \mathbb{E} |y_\perp|^{2q} \bigr)^{1/(2q)} \le C \, \bigl( w_\star^\top \Sigma w_\star \bigr)^{1/2} .$$

```quote
Let $x$ satisfy the centering and covariance requirements of Assumption 2.1a and the moment bound in Assumption 2.1c. Let $y\in L^{2q}$, and define [...] Suppose $\|y_{\perp}\|_{L^{2q}}\leq C_{y}s_{\star}$ for a fixed constant $C_{y}$, and suppose Assumption 4.1 holds with this $w_{\star}$.
```

> [!notation]
> - $w_\star$ — the weights of the best linear prediction of the label.
> - $y_\perp$ — the part of the label that the best linear prediction leaves over; it is uncorrelated with the input.
> - $q$ — half the order of the moment.
> - $C$ — the constant of the bound.

## Remarks

- For isotropic Gaussian inputs and a target that depends on one direction, a nonzero correlation means [[Information exponent|information exponent]] one.
- For a fixed sum of ridge functions the bound on the remainder holds with some constant, and what is asked is that their linear parts do not cancel (Section 4.3).
