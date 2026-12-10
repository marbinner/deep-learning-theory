---
type: definition
kind: quantity
summary: The exponent of the power law that a heavy-tailed distribution follows, smaller values meaning heavier tails.
source: "[[gurbuzbalaban2021heavy]]"
locator: "Section 2"
review: draft
---

Let $Z$ be a real-valued random variable whose right tail decays as a power law,

$$\mathbb{P}(Z \ge v) \sim c\, v^{-\alpha} \quad \text{as } v \to \infty ,$$

with $c > 0$ and $\alpha > 0$. The **tail index** of $Z$ is the exponent $\alpha$: it sets how fast the tail falls, and a smaller $\alpha$ is a heavier tail. For a random vector, the tail index is the exponent of a projection of the vector onto a unit direction.

```quote
One important class of the heavy-tailed distributions is the distributions with power-law decay, which is the focus of our paper. That is, $\mathbb{P}(X\geq x)\sim c_{0}x^{-\alpha}$ as $x\rightarrow\infty$ for some $c_{0}>0$ and $\alpha>0$, where $\alpha>0$ is known as the tail-index, which determines the tail thickness of the distribution.
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $v$ — a threshold in the tail of the distribution.
> - $c$ — a positive constant.
> - $\alpha$ — the tail index.
> - $r$ — the order of a moment.

## Remarks

- The definition is the one of [[gurbuzbalaban2021heavy]], Section 2, which also calls the exponent the tail thickness. [[simsekli2019tail]] uses the same word for the exponent of a symmetric $\alpha$-stable law, where the density falls as $1/|x|^{\alpha+1}$.
- For a symmetric $\alpha$-stable distribution with $0 < \alpha < 2$ the tail index is also the order above which the moments are infinite: the moment of order $r$ is finite exactly when $r < \alpha$, so a tail index below two means an infinite variance. This is stated in the same section of [[gurbuzbalaban2021heavy]].
- The tail index of a distribution with a power-law tail is not the same as the decay rate that the [[Heavy-tailed distribution|definition of a heavy-tailed distribution]] asks for: every power law is heavy-tailed, and a log-normal distribution is heavy-tailed with no tail index of this form.
