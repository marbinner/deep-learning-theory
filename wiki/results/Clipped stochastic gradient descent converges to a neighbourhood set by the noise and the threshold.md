---
type: result
summary: Clipped stochastic gradient descent with bounded variance reaches a neighbourhood of a stationary point whose radius is of order the smaller of the noise scale and the noise scale squared over the threshold, plus the usual terms.
rigor: proved
kind: theorem
provenance: published
source: "[[koloskova2023revisiting]]"
locator: "Theorem 3.3"
assumes: ["[[Local smoothness increasing with the gradient norm]]", "[[Objective bounded below by its smallest value]]", "[[Bounded variance of the stochastic gradient]]", "[[Gradient clipping (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Gradient clipping]]"]
quantity: ["[[Gradient norm of the iterates]]"]
review: draft
---

Let the objective $\mathcal{L}$ be differentiable, [[Local smoothness increasing with the gradient norm|locally smooth with constants $L_0$ and $L_1$]], bounded below by $L_\star$, and let $F_0 = \mathcal{L}(\theta_0) - L_\star$. Let the stochastic gradient have [[Bounded variance of the stochastic gradient|bounded variance $\nu^2$]]. Run [[Gradient clipping (definition)|clipped stochastic gradient descent]] with a constant step size $\eta \le 1/(9(L_0 + cL_1))$ and clipping threshold $c > 0$. Then the smallest expected gradient norm along the run satisfies

$$\min_{t \le N} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert \bigr] \le O\left( \min\left\{ \nu, \frac{\nu^2}{c} \right\} + \sqrt{\eta (L_0 + cL_1)} \, \nu + \sqrt{\frac{F_0}{\eta N}} + \frac{F_0}{\eta N c} \right).$$

The first term does not decrease with the step size or with the number of steps: it is how far from stationary clipping can leave the run, measured by the gradient norm, and it shrinks as the threshold grows.

```quote
#### Theorem 3.3 .

If $f$ is $(L_{0},L_{1})$-smooth (but not necessarily convex) and we run clipped SGD for $T$ steps with step-size $\eta\leq 1/[9(L_{0}+cL_{1})]$, then $\min_{t\in[0,T]}\mathbb{E}\left\|\nabla f(\mathbf{x}_{t})\right\|$ is upper bounded by

$\displaystyle\mathcal{O}\left(\min\Big\{\sigma,\frac{\sigma^{2}}{c}\Big\}+\sqrt{\eta(L_{0}+cL_{1})}\sigma+\sqrt{\frac{F_{0}}{\eta T}}+\frac{F_{0}}{\eta Tc}\right)\,,$

where $F_{0}=f(\mathbf{x}_{0})-f^{\star}$.
```

> [!notation]
> - $F_0$ — the initial gap: the value of the objective at the initialization minus its smallest value.
> - $N$ — the number of gradient steps that the algorithm takes.

## Proof

In the source, Appendix C. The proof splits the run into two cases by the size of the threshold relative to the noise scale. When the threshold is at most four times the noise scale it shows that the gradient norm falls to order $\sigma$; when it is larger it writes the clipped update as a biased gradient step and bounds the bias by $\sigma^2/c$ using the fact that the clipping operation is a projection onto a ball.

## Remarks

- The source writes the parameters as `x`, the objective as `f`, and the number of steps as `T`; this note writes $\theta$, $\mathcal{L}$ and $N$, as the [[Notation]] does, and writes the noise scale `ν` where the source writes `σ`, since the wiki's $\sigma$ is the standard deviation of the label noise; it keeps `c` for the threshold.
- The measure is the smallest expected gradient norm along the run, and the expectation is over the minibatch draws; the bound is in expectation and not with high probability.
- The bound says that clipping cannot drive the gradient norm below the first term, of order $\sigma$ for a small threshold and $\sigma^2/c$ for a large one; [[Clipping with a threshold at most twice the noise scale leaves fixed points away from the stationary points]] shows that this term is attained, so it is not an artefact of the proof.
- The condition on the step size depends on $L_0$, $L_1$ and $c$; the source notes that the threshold is often fixed by other requirements, such as privacy, so the guarantee is stated for any threshold.
