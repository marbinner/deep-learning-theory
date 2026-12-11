---
type: definition
kind: object
summary: The labels of phase retrieval are the squared magnitudes of the projections of one unknown signal on the inputs, so the sign of every projection is unobserved and the signal is recoverable only up to its sign.
axis: target
source: "[[mondelli2019fundamental]]"
locator: "Section 1, Eq. (2)"
models: ["[[Phase retrieval]]"]
review: draft
---

A **phase retrieval** model is a model of the labels in which each label is the squared magnitude of one projection of a signal, with no noise: the input $x \in \mathbb{R}^d$, the signal $\theta^\star \in \mathbb{R}^d$, and

$$y = \left( x^\top \theta^\star \right)^2 .$$

The signal enters only through the one projection $x^\top \theta^\star$, and the label depends on its sign not at all: replacing $\theta^\star$ by $-\theta^\star$ leaves every label unchanged, so the signal can be recovered only up to its sign. The model is a [[Generalized linear model (definition)|generalized linear model]] with the output function $\varphi(z) = z^2$, the case [[mondelli2019fundamental]] call real phase retrieval; [[wang2021taf]] states the same labels without the factor of $1/\sqrt{d}$ that the generalized linear model carries, since the model is quadratic in the signal and not linear. Adding Gaussian noise of variance $\sigma^2$ to the label, $y = (x^\top \theta^\star)^2 + \varepsilon$, is the model of the thresholds of [[Phase retrieval below one half measurement per dimension is information-theoretically impossible]] and [[A spectral estimator weakly recovers phase retrieval above one half measurement per dimension]]; the definition does not require noise, and neither of the two results below is stated with it. The distribution of the inputs is no part of the definition: the results below take [[Gaussian design for phase retrieval]].

```quote
In this work, we consider the problem of recovering a signal ${\bm{x}}$ of dimension $d$, given $n$ generalized linear measurements. [...] For the problem of phase retrieval, the model (1) is specialized to

$$y_{i}=|\langle{\bm{x}},{\bm{a}}_{i}\rangle|^{2}+w_{i},\qquad i\in\{1,\ldots,n\}\,,$$

(2)

where $w_{i}$ is noise.
```

> [!notation]
> - $\theta^\star$ — the signal to recover, a vector in $\mathbb{R}^d$; only its sign is unobservable.

## Remarks

- The source writes the signal `x`, the inputs `a_i` and the noise `w_i`; this note writes the signal $\theta^\star$, the input $x$ and the noise $\varepsilon$, with the wiki's symbols for them. The source's inputs have covariance $I_d/d$ and its signal has norm $\sqrt{d}$ ([[Signal uniform on the sphere]]), so that the projection of Eq. (2) of the source is $x^\top \theta^\star/\sqrt{d}$ in this note's notation; the two are the same model after rescaling the inputs, as [[Signal uniform on the sphere]] says.
- The source also treats the complex case, in which the label is the squared modulus of a complex projection and the unobservable factor is a phase on the unit circle rather than a sign. This note is the real case, the one the two thresholds of this page are about.
- The model is not a [[Single-index models (definition)|single-index model]] of the kind that page defines: its link is the square, which has a non-zero derivative at the origin only in the sense of a quadratic, and the sign of the projection is lost rather than passed through a link. The article on the model system is [[Phase retrieval]].
- Nothing in the definition says how the signal is drawn, how many measurements there are, or which estimator is used; each of those is a condition of its own, named by the results below.
