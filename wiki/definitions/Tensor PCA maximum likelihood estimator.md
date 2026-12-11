---
type: definition
kind: procedure
summary: "The unit vector that maximizes the inner product of the observed tensor with its rank-one power, the estimator that tensor PCA asks for when computation is free."
axis: algorithm
source: "[[montanari2014statistical]]"
models: ["[[Tensor PCA]]"]
locator: "Eq. (1) and the Tensor PCA problem, Section 1"
review: draft
---

The **maximum likelihood estimator of a [[Spiked tensor model]]** is the unit vector

$$\hat v^{\mathrm{ML}} = \operatorname*{arg\,max}_{\lVert \hat v \rVert = 1} \langle T, \hat v^{\otimes k} \rangle ,$$

the maximizer of the inner product of the observed tensor $T$ with the $k$-th tensor power of a unit vector, written with the symbol $\hat v$ of the [[Spike recovery loss]]. Under the Gaussian noise of the model it is the maximum likelihood estimator, and it is the rank-one symmetric approximation of $T$ that tensor PCA asks for. The source notes that solving this problem exactly is in general NP hard, citing Hillar and Lim (Section 1).

```quote
It is immediate to see that maximum-likelihood estimator $\mathbf{v}^{\mbox{\tiny\sc ML}}$ is given by a solution of the following problem

maximize
$\displaystyle\;\;\;\,\langle\mathbf{X},\mathbf{v}{{}^{\otimes k}}\rangle,$

Tensor PCA

subject to
$\displaystyle\;\;\;\;\|\mathbf{v}\|_{2}=1\,.$
```

## Remarks

- The source writes the estimator as `\hat{v}^{ML}` and the observed tensor as `X`; this note writes $\hat v^{\mathrm{ML}}$ and $T$.
- The estimator is defined by an optimization problem, not by an algorithm that solves it: Theorem 2 of the source bounds its loss, and the polynomial-time algorithms it analyses are different procedures, which do not solve this problem exactly.
- The notation block of [[Spike recovery loss]] declares $\hat v$, and this note uses it: the superscript marks the particular estimate.
