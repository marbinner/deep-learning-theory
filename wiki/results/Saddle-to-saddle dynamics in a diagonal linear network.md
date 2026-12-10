---
type: result
summary: In the limit of a vanishing initialization, gradient flow over a two-layer diagonal linear network follows a piecewise-constant process that jumps between saddles of the training loss and ends at the minimum l1-norm solution.
rigor: proved
kind: theorem
provenance: published
source: "[[pesme2023saddle]]"
locator: "Theorem 2"
assumes: ["[[Inputs in general position]]", "[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Initialization at a vanishing scale]]"]
independent-of: [target, regime]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Train a [[Diagonal linear network (definition)|diagonal linear network]] by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]] over $n$ samples whose inputs are in [[Inputs in general position|general position]], from an [[Initialization at a vanishing scale|initialization at a vanishing scale]] $\alpha$. Write $\beta^\alpha_t \in \mathbb{R}^d$ for the coefficient vector that the network computes at time $t$, so that its prediction on an input $x$ is $x^\top \beta^\alpha_t$, and write $\tilde \beta^\alpha_t = \beta^\alpha_{t \log(1/\alpha)}$ for the trajectory with time rescaled by $\log(1/\alpha)$.

Then there is a number $J$ of jumps, coefficient vectors $\beta_0 = 0, \beta_1, \ldots, \beta_J$ and times $0 = t_0 < t_1 < \cdots < t_J$ such that, as $\alpha \to 0$, the rescaled trajectory $\tilde \beta^\alpha$ converges to the piecewise-constant process that equals $\beta_k$ on the interval $(t_k, t_{k+1})$, uniformly on every compact interval of $[0, \infty)$ that contains none of the times $t_1, \ldots, t_J$. The last vector $\beta_J$ is the minimum $\ell_1$-norm solution of the regression problem, and $\beta_0, \ldots, \beta_{J-1}$ are saddles of the training loss in the parameters.

The vectors and the times are the outputs of a recursion on a vector $s \in [-1,1]^d$ and a time $t$. Start from $\beta = 0$, $s = 0$ and $t = 0$. While $\nabla Q(\beta) \ne 0$, let $\mathcal{A} = \{j : \nabla Q(\beta)_j \ne 0\}$, let $\Delta$ be the smallest $\delta > 0$ for which $s_j - \delta \nabla Q(\beta)_j \in \{-1,1\}$ for some $j \in \mathcal{A}$, put $t \leftarrow t + \Delta$ and $s \leftarrow s - \Delta \nabla Q(\beta)$, and replace $\beta$ by the minimizer of $Q$ over the vectors with $\beta_j \ge 0$ where $s_j = 1$, $\beta_j \le 0$ where $s_j = -1$, and $\beta_j = 0$ where $-1 < s_j < 1$.

```quote
Let the saddles $(\beta_{0}=\mathbf{0},\beta_{1},\dots,\beta_{p-1},\beta_{p}=\beta^{\star}_{\ell_{1}})$ and jump times $(t_{0}=0,t_{1},\dots,t_{p})$ be the outputs of Algorithm 1 and let $(\tilde{\beta}^{\circ}_{t})_{t}$ be the piecewise constant process defined as follows: [...] The accelerated flow $(\tilde{\beta}^{\alpha}_{t})_{t}$ defined in Equation 9 uniformly converges towards the limiting process $(\tilde{\beta}^{\circ}_{t})_{t}$ on any compact subset of $\mathbb{R}_{\geq 0}\backslash\{t_{1},\dots,t_{p}\}$.
```

> [!notation]
> - $\beta$ — the coefficient vector of the diagonal linear network: the prediction on an input $x$ is $x^\top \beta$.
> - $J$ — the number of jumps of the limiting process.
> - $Q$ — the convex loss as a function of the coefficient vector, $Q(\beta) = \frac{1}{2n} \sum_{i=1}^n (x_i^\top \beta - y_i)^2$.
> - $s$ — the vector in $[-1,1]^d$ that accumulates the gradient along the limiting process.
> - $\mathcal{A}$ — the set of coordinates whose gradient is nonzero at the current value.
> - $\Delta$ — the time the process spends at the current value before the next jump.
> - $\delta$ — a trial time increment in the recursion, of which $\Delta$ is the smallest admissible one.

## Proof

In the source, Section 4 and Appendix E. The proof reparametrizes time by arc length, so that the speed of the iterates is bounded and Arzelà–Ascoli gives a limit; the limit satisfies a subdifferential inclusion for the $\ell_1$-norm, and the recursion is the one that this inclusion forces.

## Remarks

- The source writes the coefficient vector as `\beta`, the convex loss as `L`, and the number of jumps as `p`. The wiki keeps $L$ for the depth and $p$ for the number of parameters.
- The limit is in the scale of the initialization alone. The statement makes no assumption on the number of samples or the dimension, so it covers the under- and the overparametrized settings.
- The convergence is uniform only on intervals that avoid the jump times, which is the strongest form available because the limit is discontinuous. The source gives no rate of convergence in $\alpha$.
- The source proves the same limit for the weights themselves, not only for the coefficient vector.
- The source identifies its recursion with the Adaptive Inverse Scale Space Method of the compressed sensing literature, and compares it with the LARS path of the Lasso.
