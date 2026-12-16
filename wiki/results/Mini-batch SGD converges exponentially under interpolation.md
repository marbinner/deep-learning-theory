---
type: result
summary: With convex non-negative smooth per-example losses vanishing at a common minimizer and a strongly convex smooth objective, constant-step-size mini-batch SGD converges exponentially.
rigor: proved
kind: theorem
provenance: published
source: "[[ma2018power]]"
locator: "Section 3, theorem in Eq. (2)"
assumes: ["[[Interpolation of the per-example losses]]", "[[Non-negative per-example losses]]", "[[Convex loss in the parameters]]", "[[Lipschitz gradient of the loss on every example]]", "[[Lipschitz gradient of the training objective]]", "[[Strong convexity of the training objective]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: ["[[Suboptimality of an iterate]]"]
uses: []
models: []
architectures: []
review: draft
---

Let the training objective be $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n}\ell_i(\theta)$, where every per-example loss $\ell_i$ is non-negative ([[Non-negative per-example losses]]), convex in the parameters ([[Convex loss in the parameters]]) and has a $\Lambda$-Lipschitz gradient ([[Lipschitz gradient of the loss on every example]]). Suppose $\mathcal{L}$ has a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), is $\mu$-strongly convex ([[Strong convexity of the training objective]]), and [[Interpolation of the per-example losses|interpolation]] holds at its minimizer $\theta^\star$. Run [[Stochastic gradient descent (definition)|mini-batch SGD]] from any $\theta_0$ with constant step size

$$\eta^\star(B) = \frac{B}{\Lambda + U(B - 1)},$$

where each step draws $B \ge 1$ training indices independently and uniformly with replacement. Then,

$$\mathbb{E}\bigl[\mathcal{L}(\theta_t)\bigr] \le \frac{U}{2}\bigl(1 - \eta^\star(B)\mu\bigr)^t \lVert \theta_0 - \theta^\star \rVert^2,$$

where the expectation is over the random mini-batches. Since interpolation and non-negativity give $\mathcal{L}(\theta^\star) = 0$, the expected objective falls geometrically at rate $1 - \eta^\star(B)\mu$.

```quote
We consider a standard setting of ERM where for all $1\leq i\leq n$, $\ell_{i}$ is non-negative, $\beta$-smooth and convex. Moreover, $\mathcal{L}({\boldsymbol{w}})=\frac{1}{n}\sum_{i=1}^{n}\ell_{i}({\boldsymbol{w}})$ is
$\lambda$-smooth and
$\alpha$-strongly convex.
It is easy to see that $\beta\geq\lambda$. This setting is naturally satisfied in many problems, e.g., in least-squares linear regression with full rank sample covariance matrix.

[...]

#### Assumption 1 (Interpolation) .

Let ${\boldsymbol{w}}^{*}\in\mathop{\mathrm{argmin}}_{{\boldsymbol{w}}\in\mathbb{R}^{d}}\mathcal{L}({\boldsymbol{w}})$. Then, for all $1\leq i\leq n$, $\ell_{i}({\boldsymbol{w}}^{*})=0$.

Note that instead of assuming that $\ell_{i}({\boldsymbol{w}}^{*})=0$, it suffices to assume that ${\boldsymbol{w}}^{*}$ is the minimizer of all $\ell_{i}$. By subtracting from each $\ell_{i}$ the offset $\ell_{i}({\boldsymbol{w}}^{*})$, we get an equivalent minimization problem where the new losses are all non-negative, and are all zero at ${\boldsymbol{w}}^{*}$.

[...]

Consider the SGD algorithm that starts at an arbitrary ${\boldsymbol{w}}_{0}\in\mathbb{R}^{d}$, and at each iteration $t$ makes an update with a constant step size $\eta$:

$\displaystyle{\boldsymbol{w}}_{t+1}$
$\displaystyle={\boldsymbol{w}}_{t}-\eta\cdot\nabla\left\{\frac{1}{m}\sum_{j=1}^{m}\ell_{i_{t}^{(j)}}({\boldsymbol{w}}_{t})\right\}$

(1)

where $m$ is the size of a mini-batch of data points whose indices $\{i_{t}^{(1)},\ldots,i_{t}^{(m)}\}$ are drawn uniformly with replacement at each iteration $t$ from $\{1,\ldots,n\}$.

The theorem below shows exponential convergence for mini-batch SGD in the interpolated regime.

#### 1 .

For the setting described above and under Assumption 1, for any mini-batch size $m\in\mathbb{N}$, the SGD iteration (1) with constant step size
$\eta^{*}(m)\triangleq\frac{m}{\beta+\lambda(m-1)}$
gives the following guarantee

$$\begin{split}\underset{{\boldsymbol{w}}_{t}}{\mathbb{E}}\left[\mathcal{L}({\boldsymbol{w}}_{t})\right]&\leq\frac{\lambda}{2}(1-\eta^{*}(m)\cdot\alpha)^{t}\left\lVert{\boldsymbol{w}}_{0}-{\boldsymbol{w}}^{*}\right\rVert^{2}\end{split}$$

(2)
```

```figure
id: interpolation-exponential-rate
title: Bound on the expected training loss of mini-batch SGD under interpolation, against the number of steps *t*, at batch size *B*
about: The bound of Eq. (2) of Theorem 1 of Ma, Bassily and Belkin (2018), Section 3, in the symbols of the statement: the expected training loss is at most (U/2)(1 − η⋆(B)μ)^t times the squared distance from the start to the minimizer. The curve is that factor (U/2)‖θ₀ − θ⋆‖²(1 − η⋆(B)μ)^t at its default ‖θ₀ − θ⋆‖² = 1, for t from 0 to 20 on a logarithmic axis, with U = μ = 1 and Λ = 2, where the per-step contraction is η⋆(B)μ = B/(q + B) with q = Λ/U − 1. It is the bound, not a simulation: the expected loss of a run lies on or under it.
x: steps *t* | 0 .. 20
y: expected training loss | 0.0000001 .. 1 | log
control: q | Λ/*U* − 1 | 0 .. 5 step 0.5 | 1
control: batch | batch size *B* | 1, 2, 4, 8, 16, 32, 64 | 2
let: rate = (q / (q + batch)) ^ x
series: bound (U/2)(*q*/(*q* + *B*))^*t* | rate / 2
```

## Proof

The source proves this in Section 3. Writing the update as a recursion for the squared distance to $\theta^\star$, it uses strong convexity of $\mathcal{L}$ and the smoothness of each $\ell_i$ together with interpolation and non-negativity, which give $\ell_i(\theta) \ge \lVert \nabla_\theta \ell_i(\theta) \rVert^2/(2\Lambda)$, to bound the expected squared gradient of the mini-batch. Choosing the interpolation parameter $p$ to minimize the contraction factor gives $\eta^\star(B)$, and smoothness of $\mathcal{L}$ at $\theta^\star$ turns the distance bound into the stated objective bound.

## Remarks

- The source writes the parameters as `w`, the batch size as `m`, the per-example smoothness as `\beta`, the objective smoothness as `\lambda`, the strong-convexity constant as `\alpha`, the minimizer as `w^*` and the step size as `\eta^*`; the wiki writes $\theta$, $B$, $\Lambda$, $U$, $\mu$, $\theta^\star$ and $\eta^\star$.
- The guarantee is for the training objective in expectation, not for the test risk, which the source says its analysis does not address. It uses per-example non-negativity and convexity, and the step size depends on the smoothness and strong-convexity constants of the objective.
- The source also discusses the critical batch size and the linear-scaling and saturation regimes (Section 3) and analyses the quadratic loss (Section 4); this note states the general theorem.
