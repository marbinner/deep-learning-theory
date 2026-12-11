---
type: definition
kind: object
summary: "The target of the model: a link function of the projection of the input on one unknown direction, with additive label noise."
axis: target
source: "[[benarous2021online]]"
locator: "Eq. (2.1), Section 2.1 and Proposition 2.1"
review: draft
---

A **single-index model** is the regression target $y = q(v_\star^\top x) + \varepsilon$, where the input $x$ is drawn from a distribution on $\mathbb{R}^d$, the direction $v_\star$ is an unknown unit vector, the link function $q : \mathbb{R} \to \mathbb{R}$ is the same for every input, and the noise $\varepsilon$ has mean zero. The source assumes the errors are i.i.d. with mean zero and finite moment of order four plus a positive margin (Proposition 2.1); this note, like [[Single-index target with additive noise]], reads the additive noise as independent of the input, which the source does not state. The labels depend on the input only through the one-dimensional projection $v_\star^\top x$; the direction $v_\star$ is the feature that a learner has to find. In the setting studied by [[benarous2021online]], the inputs are isotropic Gaussian and the learner minimizes the squared loss.

```quote
Let $v_{0}\in\mathbb{S}^{N-1}$ be a fixed unit vector and suppose that we are given some (possibly non-linear) activation function $f:\mathbb{R}\to\mathbb{R}$, some feature vectors $(a^{\ell})_{\ell=1,...,M}$, and with these, $M$ noisy responses of the form $$y^{\ell}=f(a^{\ell}\cdot v_{0}){+\epsilon^{\ell}}\,.$$ [...] Our goal is to estimate $v_{0}$ given this data. [...] It is sometimes called a teacher-student network, a single-index model, or seen as a special class of generalized linear models
```

> [!notation]
> - $q$ — the link function of the single-index model.
> - $v_\star$ — the direction of the single-index model, a unit vector.
> - $\varepsilon$ — the additive label noise of the single-index model.

## Remarks

- The source states the model as supervised learning for a single-layer network: the link is an activation function `f` of a one-hidden-layer network whose input direction is `v_0`, and the paper's noise is `ε`. The conditions the source puts on the link and the noise in Proposition 2.1 — differentiable almost everywhere, derivative of at most polynomial growth, noise i.i.d. with mean zero, finite variance and finite moment of order four plus a positive margin — are those of [[Single-index target with additive noise]], which adds them to the definition.
- The source's own name for the task is the one this note takes: "a single-index model", among "teacher-student network" and "a special class of generalized linear models" (Section 2.1). The article on the model system is [[Single-index models]]; this note is its target.
- The link may be linear, so linear regression with isotropic Gaussian inputs is a single-index model with the identity link; the Hermite polynomial of degree $k$ has information exponent $k$ (see [[The information exponent of a single-index target is its first non-zero Hermite degree]]).
- A target that depends on several directions through separate links is a multi-index model, the subject of [[Multi-index models]]; the conditions on that target are [[Low-degree polynomial target on a low-dimensional subspace]] and [[Orthogonal multi-index target]]. [[ren2024learning]] write that when the relevant dimension is one, the multi-index model "is known as the single-index model" (Section 1).
