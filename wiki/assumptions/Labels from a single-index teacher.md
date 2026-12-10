---
type: assumption
summary: The labels are a fixed function of one projection of the input on a unit direction, with no label noise.
axis: target
source: "[[hu2022universality]]"
locator: "Eq. (5), Assumption (A.3) and Assumption (A.7)"
review: draft
---

The labels are

$$y_t = q\big(\xi^\top x_t\big),$$

where $\xi \in \mathbb{R}^d$ is a fixed direction of unit norm, which may be unknown, and $q$ is a function of one variable that grows no faster than a polynomial. There is no label noise: the label is a deterministic function of the input, and the only randomness in the pair $(x_t, y_t)$ is that of the input.

> [!notation]
> - $\xi$ — the direction of the teacher: the unit vector whose projection the labels depend on.
> - $q$ — the link function of the teacher: the function that maps the projection to the label.

```quote
Specifically, we assume that $\boldsymbol{g}_{t}\overset{\text{i.i.d.}}{\sim}\mathcal{N}(0,\boldsymbol{I}_{d})$ and $$y_{t}=\theta_{\text{teach}}(\boldsymbol{g}_{t}^{\mkern-1.5mu\mathsf{T}}\boldsymbol{\xi}),$$ [...] where $\boldsymbol{\xi}\in\mathbb{R}^{d}$ is a fixed and unknown teacher vector, and $\theta_{\text{teach}}(\cdot)$ is an unknown function. [...] The unknown teacher vector $\boldsymbol{\xi}$ in (5) is deterministic, with $\lVert\boldsymbol{\xi}\rVert=1$.
```

## Remarks

- The source calls $q$ the teacher, and its Assumption (A.7) bounds it and the post-processing function of its generalization error together by a constant times a power of the argument. This note keeps the bound on $q$ and leaves the post-processing function to the statement that uses it.
- A single-index target with no noise is the target of the [[Random features model]] in the form in which the Gaussian equivalence is proved. [[Single-index target with additive noise]] states a related target, with noise and a differentiable link.
- The source writes the input as `\boldsymbol{g}_t`, the direction as `\boldsymbol{\xi}` and the link as `\theta_{\text{teach}}`; this note writes $x_t$, $\xi$ and $q$, because the wiki reserves $\theta$ for the parameters of a model.
