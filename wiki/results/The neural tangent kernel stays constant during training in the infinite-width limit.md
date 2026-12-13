---
type: result
summary: In the infinite-width limit the neural tangent kernel stays equal to its initialization on any finite time interval; the network function obeys a linear equation with the limiting kernel.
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

where $\Theta$ is the limiting kernel of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]]. Consequently the network function obeys the differential equation

$$\partial_t f_t = \Phi_{\Theta}\bigl(\langle r_t, \cdot \rangle\bigr);$$

when the training direction is the negative kernel gradient of a cost, this is kernel gradient descent with the fixed kernel $\Theta$.

```quote
Assume that $\sigma$ is a Lipschitz, twice differentiable nonlinearity function, with bounded second derivative. For any $T$ such that the integral $\int_{0}^{T}\|d_{t}\|_{p^{in}}dt$ stays stochastically bounded, as $n_{1},...,n_{L-1}\to\infty$ sequentially, we have, uniformly for $t\in[0,T]$,

$$\Theta^{(L)}(t)\to\Theta^{(L)}_{\infty}\otimes Id_{n_{L}}.$$

As a consequence, in this limit, the dynamics of $f_{\theta}$ is described by the differential equation

$\displaystyle\partial_{t}f_{\theta(t)}=\Phi_{\Theta^{(L)}_{\infty}\otimes Id_{n_{L}}}\left(\left<d_{t},\cdot\right>_{p^{in}}\right).$
```

> [!notation]
> - $r_t$ — the training direction in function space at time $t$.
> - $\tau$ — the time horizon up to which the kernel is controlled.
> - $\Phi_{K}$ — the map of the source that turns a training direction into the function it moves along under the kernel $K$: $\Phi_{K}$ applied to a linear form on function space is the function whose value at $x$ is that form applied to $K(x,\cdot)$ on the training inputs (the source's `Phi_K`, Section 3).

## Proof

In the source, Appendix A.2. The proof follows the growth of the weights and pre-activations of the last layer with a Grönwall bound (line 754) and shows that they move by $O(1/\sqrt{m_{L-1}})$ on $[0, \tau]$, $m_{L-1}$ being the last hidden width, the input width of the output layer, while the output width $m_L$ stays fixed as the hidden widths grow (lines 755-758).

## Remarks

- The source writes `d_t` for the training direction and `p^{in}` for the empirical distribution of the inputs; this page writes $r_t$ because $d$ is the input dimension and $\mathrm{d}$ the differential.
- The source states the result for the sequential width limit, for a training direction that may come from another network, and with the function-space inner product under the empirical input distribution. The squared loss is the case in which the integral is bounded because the loss decreases. The word "sequentially" is the appendix's (line 689); the statement of Theorem 2 in the body (line 239) does not carry it.
- The theorem controls a finite time horizon. It does not say that the kernel is constant for all time at finite width.
