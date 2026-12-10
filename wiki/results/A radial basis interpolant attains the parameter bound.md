---
type: result
summary: A sum of radial basis functions interpolates any labels in the interval from minus one to one on a uniform sample of the sphere at n(d+1) parameters, with a Lipschitz constant of order one.
rigor: proved
kind: proposition
provenance: published
source: "[[bubeck2023universal]]"
locator: "Remark 1.1"
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Labels in the interval from minus one to one]]", "[[Sample size at most a polynomial in the dimension]]", "[[Sum of radial basis functions]]"]
independent-of: [initialization, algorithm, objective]
quantity: ["[[Lipschitz constant]]"]
about: ["[[Law of robustness]]"]
review: draft
---

Let the inputs be $n$ independent draws from the uniform distribution on the unit sphere ([[inputs uniform on the unit sphere]]), with a [[sample size at most a polynomial in the dimension]], and let the labels be any numbers in $[-1,1]$. Then, with probability at least $1-\mathrm{e}^{-\Omega(d)}$ over the sample, the points are pairwise at distance at least one. Under that event the values of the labels on the sample extend to a function on $\mathbb{R}^d$ with [[lipschitz constant]] at most $2$, by the Kirszbraun extension theorem, and the [[sum of radial basis functions]] of the sample is an explicit interpolant determined by the $n(d+1)$ numbers that make up the sample. Hence a class of $p = n(d+1)$ parameters contains an interpolant of the sample whose Lipschitz constant is of order one, a constant that does not depend on $n$ or on $d$.

> [!notation]
> - $\tilde d$ — the dimension of the subspace onto which the inputs are projected in the remark below, $\tilde d = p/n$.

```quote
with probability $1-e^{-\Omega(d)}$ we have $||x_{i}-x_{j}||\geq 1$ for all $1\leq i\neq j\leq n$ so long as $n\leq\mathrm{poly}(d)$. In this case we may apply the Kirszbraun extension theorem to find a suitable $f$ regardless of the labels $y_{i}$. [...] In fact this construction requires only $p=n(d+1)$ parameters to specify the values $(x_{i},y_{i})_{i\in[n]}$ and thus determine the function $f$. Hence $p=n(d+1)$ parameters suffice for robust interpolation, i.e. Theorem 1 is essentially best possible when $\mathrm{Lip}(f)=O(1)$.
```

## Proof

In the source, Remark 1.1. The points of a uniform sample of size at most a polynomial in the dimension are pairwise at distance at least one with probability $1-\mathrm{e}^{-\Omega(d)}$. The labels lie in $[-1,1]$, so the map from a point of the sample to its label is two-Lipschitz on the sample, and the Kirszbraun extension theorem extends it to a function of the same Lipschitz constant on all of $\mathbb{R}^d$. The function is fixed by the values on the sample, which are the $n(d+1)$ numbers that the sample consists of.

## Remarks

- The construction does not depend on the labels: it interpolates whatever labels in $[-1,1]$ the sample carries, including random ones. That is why it is the endpoint of the tradeoff that the law of robustness describes: at $p = nd$ parameters a Lipschitz constant of order one is attainable, and the source states the law as essentially best possible at a constant Lipschitz constant.
- The source notes that the same construction traces the whole tradeoff curve. Projecting the inputs onto a fixed subspace of dimension $\tilde d = p/n$ gives projected points at pairwise distance of order $\sqrt{\tilde d/d}$ with high probability, and the same construction on them uses $p$ parameters and has a Lipschitz constant of order $\sqrt{nd/p}$, for every $p$ between $\widetilde{\Omega}(n)$ and $nd$.
- The source's sphere is $\mathbb{S}^{d-1}$ in $\mathbb{R}^d$, the wiki's convention; [[inputs uniform on the unit sphere]] writes it as $\mathbb{S}^d$ in $\mathbb{R}^{d+1}$, one index higher. The condition is the same and the statement above uses the source's dimension.
- The sum of radial basis functions is explicit but its Lipschitz constant is not the two of the extension: bumps that overlap add their gradients. The bound of the statement is the one that the extension gives.
