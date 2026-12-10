---
type: assumption
summary: Every input is a vector of pixel values in the box $[0, 1]^d$, as the image classifiers of the adversarial-examples sources take it.
axis: data
source: "[[szegedy2014intriguing]]"
locator: "Section 4.1"
review: draft
---

The input space is the box $\mathcal{X} = [0, 1]^d$: every coordinate of every input lies between $0$ and $1$. Nothing is assumed about how the inputs are distributed inside it. Kurakin et al. work on the same box in integer pixel values, $0$ to $255$.

```quote
We also assume that $f$ has an associated continuous loss function [...] For a given $x\in\mathbb{R}^{m}$ image and target label $l\in\{1\dots k\}$, we aim to solve the following box-constrained optimization problem: [...] The minimizer $r$ might not be unique, but we denote one such $x+r$ for an arbitrarily chosen minimizer by $D(x,l)$. [...] Informally, $x+r$ is the closest image to $x$ classified as $l$ by $f$.
```

## Remarks

- [[Inputs in the unit ball]] is a different condition: it bounds the Euclidean norm of the input, not each coordinate. For images the box is the natural one, since the pixel values of an image lie in a fixed range.
- The box is what makes the perturbation sets of [[Adversarial perturbation]] meaningful: the adversarial example has to stay in the box, so a perturbation of radius $\varepsilon$ can move a coordinate by at most $\varepsilon$ and no pixel leaves the range of the data.

> [!notation]
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
