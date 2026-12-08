---
type: result
summary: In the infinite-width limit the neural tangent kernel stays equal to its value at initialization, uniformly on any finite time interval, so the network function follows kernel gradient descent with the limiting kernel.
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2018neural]]"
locator: "Theorem 2"
assumes: ["[[NTK parameterization]]", "[[Wide hidden layers]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[The tangent kernel of a wide network converges to a deterministic limit at initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Consider the network of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]] under the [[NTK parameterization]], with an activation $\varphi$ that is Lipschitz and twice differentiable with bounded second derivative, in the limit of [[wide hidden layers]]. Let the parameters follow a training direction $r_t$ in function space,

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = \nabla_\theta \bigl\langle f(\cdot; \theta_t), r_t \bigr\rangle,$$

where the inner product averages over the training inputs,

and suppose that for some $\tau > 0$ the integral $\int_0^\tau \lVert r_t \rVert \,\mathrm{d}t$ stays stochastically bounded as the widths grow. Then, uniformly for $t \in [0, \tau]$,

$$\hat\Theta_t \to \Theta \otimes I \quad \text{in probability},$$

where $\Theta$ is the limiting kernel of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]]. Consequently the network function evolves by kernel gradient descent with the fixed kernel $\Theta$.

> [!notation]
> - $r_t$ — the training direction in function space at time $t$.
> - $\tau$ — the time horizon up to which the kernel is controlled.

## Proof

In the source, Appendix A.2. The proof follows the growth of the weights and pre-activations with a Grönwall bound (Appendix A.3) and shows that their variation is $O(1/\sqrt{m})$ on $[0, \tau]$.

## Remarks

- The source writes `d_t` for the training direction and `p^{in}` for the empirical distribution of the inputs; this page writes $r_t$ because $d$ is the input dimension and $\mathrm{d}$ the differential.
- The source states the result for the sequential width limit, for a training direction that may come from another network, and with the function-space inner product under the empirical input distribution. The squared loss is the case in which the integral is bounded because the loss decreases.
- The theorem controls a finite time horizon. It does not say that the kernel is constant for all time at finite width.
