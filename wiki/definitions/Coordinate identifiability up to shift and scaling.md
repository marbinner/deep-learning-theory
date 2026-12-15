---
type: definition
kind: property
summary: An encoder coordinate identifies a latent coordinate up to shift and scaling when the one is a constant times the other plus a constant on the supports.
source: "[[ahuja2023interventional]]"
locator: "Theorem 5.3"
review: draft
---

Let $z_i$ be a coordinate of the latent variable $z \in \mathbb{R}^r$ of a [[Causal representation model (definition)|causal representation model]] and let $\hat z_k = \psi_k(x)$ be a coordinate of an encoder output on the observation $x = g(z)$. That encoder coordinate **identifies $z_i$ up to shift and scaling** when there are constants $a$ and $\beta$ such that

$$\hat z_k = a z_i + \beta \qquad \text{for every } z \in \mathcal{Z} \cup \mathcal{Z}^{(i)}.$$

```quote
The autoencoder that solves Eq. 3 under Constraint 4.3, Constraint 5.1 identifies the intervened latent $z_{i}$ up to shift and scaling, i.e., $\hat{z}_{k}=ez_{i}+b$, where $e\in\mathbb{R},b\in\mathbb{R}$.
```

> [!notation]
> - $a$ — the scale: the constant multiplying the latent coordinate. The source writes `e`.
> - $\beta$ — the shift: the constant added to the scaled latent coordinate.

## Remarks

The source writes the scale as `e` and the shift as `b`; this note writes them $a$ and $\beta$, because $b$ is the wiki-wide bias vector and the base of the exponential is written $\mathrm{e}$. The definition uses the source's allowance that the constants are real numbers; the theorem's statement does not add a condition that the scale is non-zero. The property is stronger than [[Affine identifiability]] when it holds for every latent coordinate with a permutation.
