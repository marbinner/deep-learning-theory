---
type: result
summary: With a threshold at most twice the noise scale, some objective with bounded variance has clipped-SGD fixed points where the gradient is at least a twelfth of the noise scale.
rigor: proved
kind: theorem
provenance: published
source: "[[koloskova2023revisiting]]"
locator: "Theorem 3.1"
assumes: ["[[Local smoothness increasing with the gradient norm]]", "[[Bounded variance of the stochastic gradient]]", "[[Gradient clipping (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Gradient clipping]]"]
quantity: ["[[Gradient norm of the iterates]]"]
review: draft
---

Fix a noise scale $\nu > 0$ and a clipping threshold $c$ with $c \le 2\nu$. Among the objectives that are differentiable, [[Local smoothness increasing with the gradient norm|locally smooth with constants $L_0 = 1$ and $L_1 = 0$]], and whose stochastic gradient has [[Bounded variance of the stochastic gradient|variance at most $\nu^2$]], there is one for which [[Gradient clipping (definition)|clipped stochastic gradient descent]] has fixed points, and at every fixed point $\theta^\star$ the gradient of the objective is bounded away from zero:

$$\lVert \nabla_\theta \mathcal{L}(\theta^\star) \rVert \ge \frac{\nu}{12}.$$

A fixed point is a parameter at which the expected clipped stochastic gradient is zero, $\mathbb{E}[\operatorname{clip}_c(g_t)] = 0$, so the run stops there although the objective is not stationary.

```quote
In fact, there exist stochastic gradient noise distributions under which critical points of clipped SGD are $\sigma$ far away from critical points of $f$.

#### Theorem 3.1 (Small clipping radius) .

We fix a class of functions that have variance at most $\sigma^{2}$ (Def 1.4) and smoothness parameters $L_{0}=1,L_{1}=0$ (Assumption 1.2). Then, for any clipping threshold $c\leq 2\sigma$, we can find a function $f$ within this fixed class such that the fixed points of clipped-SGD exist (i.e. points $\mathbf{x}^{\star}$ which verify $\mathbb{E}\left[{\rm clip}_{c}(\nabla f_{\xi}(\mathbf{x}^{\star}))\right]=0$), and that for all such fixed-points $\mathbf{x}^{\star}$ of clipped-SGD it holds that $\left\|\nabla f(\mathbf{x}^{\star})\right\|\geq\sigma/12$.
```

> [!notation]
> - $\theta^\star$ — a fixed point of clipped stochastic gradient descent: a parameter at which the expected clipped stochastic gradient is zero.

## Proof

In the source, Appendix C.5. The construction takes a one-dimensional objective whose stochastic version is a quadratic centred at either of two points, one with small probability and a large displacement, so that the expected objective is a quadratic but the expected clipped stochastic gradient is not the clipped gradient of that quadratic. Clipping is a projection onto a ball, which pulls the expected clipped gradient towards the origin, and the choice of displacement and probability makes the fixed point land a distance of order $\nu$ from the minimizer. The source states the construction for the class with $L_0 = 1$ and $L_1 = 0$ and notes that the lower bound depends on the noise being bounded only in expectation.

## Remarks

- The source writes the objective as `f`, the stochastic objective of a sample as `f_ξ`, the parameters as `x`, the fixed point as `x^\star` and the noise scale as `σ`; this note writes $\mathcal{L}$, $g_t$, $\theta$, $\theta^\star$ and $\nu$, as the [[Notation]] does, since the wiki's $\sigma$ is the standard deviation of the label noise.
- The theorem is a statement about one constructed objective in the class, not about every objective in it: it shows that no clipping threshold below twice the noise scale makes clipped stochastic gradient descent converge to a stationary point on the whole class.
- The source gives a second construction under the same conditions with the larger bound of order $\nu^2/c$ on the gradient norm at the fixed point (Theorem 3.2); together with [[Clipped stochastic gradient descent converges to a neighbourhood set by the noise and the threshold]] it says that the neighbourhood in that bound is attained.
- The statement is about the fixed points of the expected clipped update, which is the limit of small step sizes; the bound of Theorem 3.3 adds the optimization terms for a finite step size.
