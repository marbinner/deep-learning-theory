---
type: result
summary: For separable binary linear classification with an exponentially tailed loss, normalized momentum mirror flow is globally defined from every finite initialization.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2026implicit]]"
locator: "Proposition 1"
assumes: ["[[Linearly separable data]]", "[[Infinite training time]]", "[[Linear predictor]]", "[[Smooth decreasing loss with an exponential tail]]", "[[Absolutely homogeneous smoothed mirror potential]]", "[[Normalized momentum mirror flow]]"]
independent-of: [initialization]
models: []
shows: ["[[Implicit bias]]"]
review: draft
---

Let the data be [[linearly separable data]], let the loss satisfy [[smooth decreasing loss with an exponential tail]], and let the mirror geometry be a smoothed absolutely homogeneous potential of [[Absolutely homogeneous smoothed mirror potential]]. Then [[Normalized momentum mirror flow|normalized momentum mirror flow]] from any finite initialization $(\theta_0, m_0)$ has a global solution: there is a continuously differentiable trajectory $(\theta(t), m(t))$ defined for every $t \ge 0$ that satisfies the flow's two equations with $\theta(0) = \theta_0$ and $m(0) = m_0$.

```quote
#### Proposition 1 .

Assume that Assumptions 1, 2 and 3 hold.
For every finite initial value $(\theta_{0},m_{0})\in\mathbb{R}^{d}\times\mathbb{R}^{d}$, there exists a global $C^{1}$ solution

$$(\theta,m):[0,\infty)\to\mathbb{R}^{d}\times\mathbb{R}^{d}$$

of (6) with $(\theta(0),m(0))=(\theta_{0},m_{0})$.
```

## Proof

In the source, Proposition 1, proved in its Appendix C: the flow's vector field is continuous — the normalized gradient is well defined and continuous and the mirror coordinate is continuous — so Peano's theorem gives a local solution; the dual norm of the moving average stays bounded by one plus its initial value, because every normalized gradient has dual norm one, and the mirror coordinate then stays bounded on any finite interval, which extends the solution to all $t \ge 0$.

## Remarks

- The result is well-posedness, not convergence: it says the flow exists forever, which is what [[Normalized momentum mirror flow converges to the maximum-margin direction of the mirror geometry]] needs as its starting point.
- The assumption list is the source's: Assumptions 1 (the loss), 2 (the potential) and 3 ([[linearly separable data]]); the boundedness of the inputs, Assumption 4 of the source, is not needed here and is not assumed.
- The statement asserts existence for every finite initialization, not uniqueness: under its assumptions the solution need not be unique, and the source says that a locally Lipschitz conjugate of the potential would give uniqueness (its Remark C.1). The time scale of the moving average enters the flow's equations but not this claim: a global solution exists from every finite initialization at every time scale.