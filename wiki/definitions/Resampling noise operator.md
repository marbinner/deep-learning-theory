---
type: definition
kind: procedure
summary: "The distribution obtained by keeping each coordinate of a draw with probability 1 minus delta and redrawing it from a reference distribution with probability delta."
source: "[[holmgren2020counterexamples]]"
locator: "Definition 2.3"
review: draft
---

Let $\nu$ be a product distribution on $\mathcal{A}^N$ and let $\mu$ be another distribution on $\mathcal{A}^N$. For $\delta\in[0,1]$, the **resampling noise operator** $T_\delta\mu$ is the distribution obtained by drawing $\xi\sim\mu$ and $\zeta\sim\nu$ independently and, independently for each coordinate $i$, keeping $\xi_i$ with probability $1-\delta$ and replacing it with $\zeta_i$ with probability $\delta$.

```quote
Let $\nu$ be a product distribution on $\Omega^{N}$ and let $\mu$ be another distribution on $\Omega^{N}$. For $\delta\in[0,1]$, let $T_{\delta}\mu$ be the distribution on $\Omega^{N}$ generated as follows. To sample $z\sim T_{\delta}\mu$, first sample $x\sim\mu$ and $y\sim\nu$ independently, and then, independently for each $i$, let

$$z_{i}=\left\{\begin{array}[]{ll}x_{i}&\text{with probability }1-\delta,\\
y_{i}&\text{with probability }\delta.\end{array}\right.$$

(Note that $T_{\delta}$ depends on $\nu$ but the notation suppresses this dependence; $\nu$ will always be clear from context.)
```

> [!notation]
> - $\mathcal{A}$ — the alphabet of one coordinate of the observation.
> - $N$ — the number of coordinates of the observation vector.
> - $\mu$ — a probability distribution on the observation: the planted distribution.
> - $\nu$ — a probability distribution on the observation: the null distribution.
> - $\delta$ — the probability that a coordinate is redrawn from $\nu$.
> - $T_\delta$ — the resampling noise operator.
> - $\xi$ — a draw from $\mu$.
> - $\zeta$ — a draw from $\nu$.

## Remarks

- The source writes the draws as `x` and `y` and the result as `z`; this note writes $\xi$, $\zeta$ and describes the coordinates of the result directly, because $x$ and $y$ are an input and a label in this wiki.
- The operator depends on $\nu$, which is suppressed from the notation in the source and here. The paper also considers a stronger noise operator that changes an adversarial $\delta$-fraction of coordinates (Section 3 of [[holmgren2020counterexamples]]).
