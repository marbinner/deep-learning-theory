---
type: result
summary: From vanishing Gaussian factors, gradient flow on a diagonal tensor of order three or more follows a staircase of learned components, whose order and times are set by the random initial factors and not by the sizes alone.
rigor: proved
kind: theorem
provenance: published
source: "[[yarotsky2026vanishing]]"
locator: "Theorem 1, Section 3"
assumes: ["[[Canonical polyadic tensor model]]", "[[Every entry of a tensor that is diagonal in orthonormal bases]]", "[[Gaussian tensor factors at a vanishing scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed finite width]]"]
about: ["[[Saddle-to-saddle dynamics]]", "[[Escape from successive saddles]]"]
review: draft
---

Let a [[Canonical polyadic tensor model|canonical polyadic tensor model]] of order $\nu \ge 3$ with $m$ terms be trained by [[Gradient flow (definition)|gradient flow]] on $\mathcal{L} = \frac12 \lVert \hat A - A^\star \rVert^2$, where the target $A^\star$ is [[Every entry of a tensor that is diagonal in orthonormal bases|diagonal in orthonormal bases]] with component sizes $s_1, \dots, s_N$, from [[Gaussian tensor factors at a vanishing scale|Gaussian factors at a scale]] $\alpha$. The numbers $\nu$, $m$ and $N$ are fixed.

Give each pair of a term $j$ and a component $i$ a clock. Let $h_a$ be the coordinate of the initial Gaussian vector $g_j^{(a)}$ along $e_i^{(a)}$, and let $z(\xi)$ solve

$$\frac{\mathrm{d} z_a}{\mathrm{d}\xi} = \prod_{k \ne a} \bar z_k , \qquad z_a(0) = h_a , \qquad a = 1, \dots, \nu .$$

The solution reaches infinity at a finite $\xi$ with probability one, and the clock $T_{ji}$ is that value of $\xi$ divided by $s_i$. Now go through the clocks from the smallest to the largest. Accept a pair if neither its term nor its component is in a pair accepted before, and drop it otherwise. Let $\mathcal{I}(\tau)$ be the set of components in accepted pairs with a clock of at most $\tau$.

Then for almost every draw of the initialization, as $\alpha \to 0$, at the training time $t = \tau \alpha^{-(\nu-2)}$

$$\hat A \to \sum_{i \in \mathcal{I}(\tau)} s_i \; e_i^{(1)} \otimes \dots \otimes e_i^{(\nu)} \qquad \text{and} \qquad \mathcal{L} \to \frac12 \sum_{i \notin \mathcal{I}(\tau)} s_i^2 ,$$

uniformly over $\tau$ in every compact set that contains no clock of an accepted pair.

The theorem covers all stages, up to any fixed multiple of the time $\alpha^{-(\nu-2)}$. With $m \ge N$ every component is learned in the end. With $m < N$ exactly $m$ components are, and they need not be the $m$ largest.

```quote
Under the setup of Section 2, for almost every realization of the Gaussian initialization, the following holds. For every compact $K\subset[0,\infty)\setminus\mathcal{T}_{*}$, [...] Hence, away from activation times, the vanishing-initialization loss converges to the staircase (7) determined by greedy matching of the activation clocks. [...] if $H<p$, it selects exactly $H$ sectors. For unequal $\lambda_{i}$, these need not be the $H$ largest coefficients because the outcome depends on the random initialization.
```

> [!notation]
> - $\alpha$ — the scale of the initialization.
> - $h_a$ — the coordinate of the initial Gaussian vector of a term along the basis vector of a component, in mode $a$.
> - $z_a$ — the solution of the equation of one pair alone; a bar is the complex conjugate, and $k$ runs over the other modes.
> - $\xi$ — the time variable of the equation of one pair.
> - $T_{ji}$ — the clock of term $j$ and component $i$.
> - $\tau$ — the training time in units of $\alpha^{-(\nu-2)}$.
> - $\mathcal{I}(\tau)$ — the set of the components that are learned by the rescaled time $\tau$.

## Proof

In the source, Appendix A3. While all factors are small, the coordinates of each pair of a term and a component move on their own, by the equation above. The pair with the smallest clock grows to order one in a vanishing interval of the rescaled time, and its component leaves the residual. The components are orthogonal, so the pairs in which neither the term nor the component is taken go on as before, and their clocks are not reset. The argument is repeated.

## Remarks

- The contrast with order two is the point of the theorem. For a matrix the singular values fix the order in the settings where the whole path is known ([[Gradient flow from a random isotropic initialization learns a truncated singular value decomposition]]). For order three or more the sizes $s_i$ scale the clocks, and the random initial factors enter them at the same order. Even with equal sizes the components are learned one after another, in a random order.
- A pair can lose although its clock is small, if its term or its component is taken first.
- The theorem is about vanishing $\alpha$ at fixed sizes and gives no rate.
- The source writes the clocks as `\tau_{ki}`, the slow time as `\theta`, the terms as atoms and the components as scalar sectors.
