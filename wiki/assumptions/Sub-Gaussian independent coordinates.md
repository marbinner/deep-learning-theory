---
type: assumption
summary: The inputs have independent coordinates, each drawn from a sub-Gaussian distribution with mean zero that gives probability less than one to every finite set of real numbers.
axis: data
source: "[[liang2020multiple]]"
locator: "Section 2.1 and Theorem 2"
review: draft
---

The inputs $x_i \in \mathbb{R}^d$ are independent draws from a product distribution $\mathcal{D} = \mathcal{P}^{\otimes d}$: their coordinates are independent, each drawn from the same distribution $\mathcal{P}$, which has mean zero, is sub-Gaussian with a constant that does not depend on the dimension, and gives probability less than one to any finite set of real numbers.

```quote
Random vectors $x_{1},\cdots,x_{n}\in\mathbb{R}^{d}$ are drawn i.i.d. from a product distribution $\mathcal{P}_{X}=\mathcal{P}^{\otimes d}$, where the distribution for each coordinate $\mathcal{P}$ is independent and satisfies the following property.
[...]
Assume that: (1) $\mathbb{E}_{z\sim\mathcal{P}}[z]=0$ and for a constant $\nu>1$, $\mathbb{P}(|z|\geq t)\leq C(1+t)^{-\nu}$ holds for all $t\geq 0$.
(2) For any set $S$ of finitely many real numbers, $\mathbb{P}(z\in S)<1$.
[...]
Let $x\sim\mathcal{P}_{X}$, $\bm{X}\sim\mathcal{P}^{n\times d}$, and $\mathcal{P}$ be sub-Gaussian.
```

> [!notation]
> - $\mathcal{P}$ — the distribution of one coordinate of an input; the input distribution is its product over the coordinates.

## Remarks

- The source's Assumption 1 also allows a polynomial tail, and Theorem 2 strengthens it to a sub-Gaussian tail; this note states the stronger condition that the theorem uses.
- Assumption 1(2), that no finite set of real numbers carries all the probability, is needed as well: without it a coordinate could be zero almost surely, and the small-ball argument of Proposition 1 would fail. It is not implied by the sub-Gaussian tail.
- The condition fixes the shape of the coordinates but not their variance; a result that needs a particular scaling says so.
