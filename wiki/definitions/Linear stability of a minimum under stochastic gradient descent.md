---
type: definition
kind: property
summary: A minimum is k-th order linearly stable for stochastic gradient descent when the k-th moment of its linearized dynamics stays bounded from every initial perturbation.
source: "[[ma2021linear]]"
locator: "Definition 5"
assumes: ["[[Interpolating minimum (definition)]]", "[[Stochastic gradient descent (definition)]]"]
review: draft
---

Let $\theta^\star$ be an [[Interpolating minimum (definition)|interpolating minimum]] of the training objective $\mathcal{L}$, with per-example Hessians $H_i$. At step $t$ let $\mathcal{I}_t$ be the batch of $B$ training examples, drawn uniformly at random at each step, and let $u_t = \tilde\theta_t - \theta^\star$ be the deviation of the linearized dynamics of [[Stochastic gradient descent (definition)|stochastic gradient descent]] from the minimum:

$$u_{t+1} = \left( I - \frac{\eta}{B} \sum_{i \in \mathcal{I}_t} H_i \right) u_t .$$

For a positive integer $k$, the minimum is **$k$-th order linearly stable** for stochastic gradient descent with learning rate $\eta$ and batch size $B$ if there is a constant $c_k$, which may depend on $k$, such that for every initial distribution of $u_0$ and every $t$

$$\bigl\lVert \mathbb{E}\, u_t^{\otimes k} \bigr\rVert_{\mathrm{F}} \le c_k \, \bigl\lVert \mathbb{E}\, u_0^{\otimes k} \bigr\rVert_{\mathrm{F}} .$$

For $k = 2$ this is **mean square stability**.

```quote
For any $k\in\mathbb{N}^{*}$, we say $W^{*}$ is $k$-th order linearly stable for SGD with learning rate $\eta$ and batch size $B$, if there exists a constant $C$ (which may depend on $k$) that satisfies

$$\left\|\mathbb{E}\tilde{W}_{t}^{\otimes k}\right\|_{F}\leq C\left\|\mathbb{E}\tilde{W}_{0}^{\otimes k}\right\|_{F},$$

for any $\tilde{W}_{t}$, $t\in\mathbb{N}^{*}$, given by the dynamics (12) from any initialization distribution of $\tilde{W}_{0}$.
```

> [!notation]
> - $u_t$ — the deviation of the linearized dynamics from the minimum at step $t$.
> - $\mathcal{I}_t$ — the batch at step $t$: the set of training examples whose gradients the step uses.
> - $c_k$ — the constant that bounds the $k$-th moment of the linearized dynamics.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.

## Remarks

- The source writes the parameters as `W`, the minimum as `W^*`, the linearized trajectory as `W~_t` and the constant as `C`; they are $\theta$, $\theta^\star$, $u_t$ and $c_k$ here. The linearized dynamics is the source's Equation (12), and the definition is its Definition 5.
- The dynamics is linear, so the $k$-th moment $\mathbb{E}\, u_t^{\otimes k}$ follows a linear recursion of its own; the definition asks that this recursion not amplify the moment, whatever the initial perturbation. The source notes that for $k=2$ the moment of order two and the squared norm are equivalent up to a factor that depends on the number of parameters, so the definition agrees with the earlier notion of mean square stability that it cites in that case.
- The deviation $u_0$ is a perturbation of the linearized dynamics and is not the initialization of the network: it may be any point, and it need not be close to the minimum because the linear system is the same everywhere. Without linear stability the iterates cannot converge to the minimum; with it they may still oscillate at a distance where the quadratic approximation fails, which the definition does not exclude.
- The definition is a property of the minimum and the optimizer together: the learning rate, the batch size and the per-example Hessians all enter it. It is not a condition that a setup is built from, so statements refer to it rather than assume it.