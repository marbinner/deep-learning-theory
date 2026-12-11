---
type: result
summary: Clipped gradient descent with exact gradients and a small enough step size reaches a small average gradient norm at the rate of unclipped gradient descent, plus a term of order one over the number of steps.
rigor: proved
kind: theorem
provenance: published
source: "[[koloskova2023revisiting]]"
locator: "Theorem 2.1"
assumes: ["[[Local smoothness increasing with the gradient norm]]", "[[Objective bounded below by its smallest value]]", "[[Gradient clipping (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Gradient clipping]]"]
quantity: ["[[Gradient norm of the iterates]]"]
review: draft
---

Let the objective $\mathcal{L}$ be differentiable, [[Local smoothness increasing with the gradient norm|locally smooth with constants $L_0$ and $L_1$]], and bounded below by $L_\star$, and let $F_0 = \mathcal{L}(\theta_0) - L_\star$ at the initialization. Run [[Gradient clipping (definition)|gradient clipping]] with exact gradients, a constant step size $\eta \le 1/(9(L_0 + cL_1))$ and clipping threshold $c > 0$. Then after $N$ steps the average norm of the gradient of the objective at the iterates satisfies

$$\frac{1}{N}\sum_{t=1}^{N} \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert \le O\left( \sqrt{\frac{F_0}{\eta N}} + \frac{F_0}{\eta N c} \right).$$

The threshold $c$ appears only in the second term, of order $1/N$; the leading term, of order $1/\sqrt{N}$, is the one that unclipped gradient descent has at the same step size.

```quote
#### Theorem 2.1 (non-convex) .

If $f$ satisfies Assumption 1.2, then clipped gradient descent (2) with deterministic gradients (8) and with stepsize $\eta\leq[9(L_{0}+cL_{1})]^{-1}$ guarantees an error:

$$\frac{1}{T}\sum_{t=1}^{T}\left\|\nabla f(\mathbf{x}_{t})\right\|\leq\mathcal{O}\left(\sqrt{\frac{F_{0}}{\eta T}}+\frac{F_{0}}{\eta Tc}\right),$$

(9)

where $T$ is the number of iterations, $F_{0}=f(\mathbf{x}_{0})-f^{\star}$.
```

> [!notation]
> - $F_0$ — the initial gap: the value of the objective at the initialization minus its smallest value.
> - $N$ — the number of gradient steps that the algorithm takes.

## Proof

In the source, as the case of zero variance of Theorem 3.3, whose proof sketch is in Section 3.2 and whose proof is in Appendix C; the source states that Theorem 2.1 is a consequence of Theorem 3.3 at zero variance.

## Remarks

- The source writes the parameters as `x` and the objective as `f`; this note writes $\theta$ and $\mathcal{L}$, as the [[Notation]] does.
- The measure is the average of the gradient norm along the run, not its smallest value and not the objective value; the source notes that this is a different measure from the average squared gradient norm in the usual bound for unclipped gradient descent.
- The step size bound depends on the unknown constants $L_0$ and $L_1$ and on the threshold $c$, so the theorem does not say that any step size converges; [[Clipped gradient descent can be arbitrarily faster than gradient descent with a fixed step size]] is the comparison with unclipped gradient descent under the second-order form of the smoothness condition.
- The theorem says nothing about the accuracy of the solution when the gradients are stochastic: with a minibatch gradient, [[Clipped stochastic gradient descent converges to a neighbourhood set by the noise and the threshold]] bounds how far from a stationary point clipping can stop.
