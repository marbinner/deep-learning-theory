---
type: assumption
summary: "The target is a sum of even functions of orthogonal directions whose weights fall as a power of the rank, each with a nonzero second Hermite coefficient, observed with Gaussian label noise."
axis: target
source: "[[defilippis2026optimal]]"
locator: "Definitions 2.1 and 2.2, Assumption 2.3"
models: ["[[Multi-index models]]"]
review: draft
---

The labels are noisy values of a [[Multi-index model (definition)|multi-index model]] that is a sum of $P$ functions of one direction each,

$$y = \sum_{k=1}^P a_k^\star\, g_k(\langle w_k^\star, x \rangle) + \sigma \xi, \qquad \xi \sim \mathcal{N}(0, 1), \quad \sigma > 0.$$

- **Directions.** The vectors $w_1^\star, \dots, w_P^\star$ are orthogonal with squared norm $d$, and are drawn uniformly among such families.
- **Weights.** They are ordered, $a_1^\star > \dots > a_P^\star$, their squares add up to one, and $a_k^\star \asymp k^{-\gamma}$ for an exponent $\gamma > 0$. For $\gamma < 1/2$ the normalization makes this $a_k^\star \asymp P^{\gamma - 1/2} k^{-\gamma}$.
- **Link functions.** Each $g_k$ is even and grows at most polynomially. For a standard normal $z$, both $\mathbb{E}\, g_k(z)^2$ and $\lvert \mathbb{E}\, g_k(z)(z^2 - 1) \rvert$ lie between two positive constants that do not depend on $k$.

```quote
Let ${\boldsymbol{W}}_{\star}=({\boldsymbol{w}}^{\star}_{k}\in\mathbb{R}^{d})_{k\in[m_{\star}]}$ denote a family of $m_{\star}$ orthogonal vectors of norm $\|{\boldsymbol{w}}^{\star}_{k}\|^{2}=d$ [...] Moreover, we say $f_{\star}$ is a scale-free hierarchical multi-index model if $a^{\star}_{k}=\Theta(k^{-\gamma})$ for some $\gamma>0$. [...] For each index $k\in[m_{\star}]$, $g_{k}$ is an even function.
```

> [!notation]
> - $P$ — the number of directions of the target; the source writes it `m_⋆`. Here $P$ counts directions, not parameters.
> - $w_k^\star$ — the $k$-th direction of the target, of squared norm $d$.
> - $a_k^\star$ — the weight of the $k$-th direction in the target.
> - $g_k$ — the function of the $k$-th direction.
> - $\gamma$ — the exponent with which the weights fall.
> - $\xi$ — the standard normal label noise.
> - $z$ — a standard normal variable: the projection $\langle w_k^\star, x \rangle$ has this distribution.

## Remarks

- The hierarchy is in the weights only. The parts of the target are independent of each other: learning one is not a step towards the next, unlike in a staircase function.
- Even link functions rule out the easy case in which the label correlates with the input itself. The nonzero second coefficient makes each direction detectable from a number of samples proportional to $d$: the [[Generative exponent|generative exponent]] is two.
- [[Orthogonal multi-index target]] is a neighbouring condition for online SGD. Its directions have equal weights, and its link also needs a coefficient of higher degree.
- $1/2$ is the exponent at which the sum of the squared weights stops converging. Above it a fixed number of directions carries most of the target; below it the weight is spread over all of them.
