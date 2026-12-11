---
type: definition
kind: property
summary: An estimator weakly recovers the signal when its correlation with the signal stays bounded away from zero as the dimension grows.
source: "[[mondelli2019fundamental]]"
locator: "Section 1, Eq. (3)"
review: draft
---

An estimator $\hat\theta$ of the signal $\theta^\star$ **weakly recovers** it when, in the limit of large dimension, the absolute correlation between the estimate and the signal stays above a positive constant:

$$\liminf_{d \to \infty} \mathbb{E}\left[\frac{\lvert \hat\theta^\top \theta^\star \rvert}{\lVert \hat\theta \rVert\, \lVert \theta^\star \rVert}\right] > \kappa$$

for some $\kappa > 0$. The expectation is over the signal, the design and the labels. Weak recovery is a weaker requirement than exact recovery: the estimate need only point in the direction of the signal, and in a model with a sign symmetry such as phase retrieval the sign cannot be recovered at all.

```quote
We focus on a regime in which both the number of measurement $n$ and the dimension of the signal $d$ tend to infinity, but their ratio $n/d$ tends to a positive constant $\delta$. The weak recovery problem requires to provide an estimate $\hat{{\bm{x}}}({\bm{y}})$ that has a positive correlation with the unknown vector ${\bm{x}}$: $$\liminf_{n\to\infty}{\mathbb{E}}\bigg\{\frac{|\langle\hat{{\bm{x}}}({\bm{y}}),{\bm{x}}\rangle|}{\left\lVert\hat{{\bm{x}}}({\bm{y}})\right\rVert_{2}\left\lVert{\bm{x}}\right\rVert_{2}}\bigg\}>\varepsilon,$$ for some $\varepsilon>0$.
```

> [!notation]
> - $\kappa$ — a positive constant: the correlation that weak recovery guarantees.

## Remarks

- The source writes the estimate as `\hat{x}(y)` and the signal as `x`; this note writes $\hat\theta$ and $\theta^\star$, the symbols of the wiki for a parameter vector and the truth.
- The property is about the estimate and the signal alone; it names no architecture, objective or algorithm, because any estimator may be tested for it.
- The page [[Generalized linear model]] uses it for phase retrieval, where the sign of the signal is unobservable, so the absolute value is needed.
