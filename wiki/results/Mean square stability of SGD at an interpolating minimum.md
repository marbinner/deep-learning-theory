---
type: result
summary: At an interpolating minimum, stochastic gradient descent is linearly stable in the mean square sense exactly when its learning rate is at most a threshold given in closed form by the per-sample Hessians and the batch size.
rigor: proved
kind: theorem
provenance: published
source: "[[mulayoff2024exact]]"
locator: "Theorem 5"
assumes: ["[[Interpolating minimum (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
quantity: ["[[Mean square stability threshold of stochastic gradient descent]]"]
uses: ["[[Mean square stability threshold of stochastic gradient descent]]", "[[Linear stability of a minimum under stochastic gradient descent]]"]
about: ["[[Linear stability of minima under SGD]]"]
review: draft
---

Let $\theta^\star$ be an [[Interpolating minimum (definition)|interpolating minimum]] of the training objective $\mathcal{L}$ on $n$ examples, with Hessian $H$ and per-example Hessians $H_i$, and let [[Stochastic gradient descent (definition)|stochastic gradient descent]] use a constant learning rate $\eta$ and batches of $B$ distinct examples, drawn uniformly and independently at each step. Let $\eta^\star_{\mathrm{var}}$ be the [[Mean square stability threshold of stochastic gradient descent|mean square stability threshold]], and let $u_t$ be the deviation of the linearized dynamics from $\theta^\star$, as in [[Linear stability of a minimum under stochastic gradient descent]]. Then

1. the component of $u_t$ in the null space of $H$ equals its initial value for every $t$;
2. the limit superior of the expected squared norm of the component of $u_t$ in the orthogonal complement of the null space of $H$ is finite if and only if $\eta \le \eta^\star_{\mathrm{var}}$;
3. that limit is zero if $\eta < \eta^\star_{\mathrm{var}}$.

```quote
Assume that ${\boldsymbol{\theta}}^{*}$ is a twice differentiable interpolating minimum. Consider the linear dynamics of $\{{\boldsymbol{\theta}}_{t}\}$ from Def. 1, and let

$${\boldsymbol{C}}\triangleq\frac{1}{2}{\boldsymbol{H}}\oplus{\boldsymbol{H}},\qquad{\boldsymbol{D}}\triangleq(1-p)\,{\boldsymbol{H}}\otimes{\boldsymbol{H}}+p\,\frac{1}{n}\smash{\sum_{i=1}^{n}}{\boldsymbol{H}}_{i}\otimes{\boldsymbol{H}}_{i},$$

(12)

where $\oplus$ denotes the Kronecker sum and $\smash{p\triangleq\frac{n-B}{B(n-1)}\in[0,1]}$ . Define

$$\eta^{*}_{\mathrm{var}}\triangleq\frac{2}{\lambda_{\max}\left({\boldsymbol{C}}^{\dagger}{\boldsymbol{D}}\right)},$$

(13)

where ${{\boldsymbol{C}}^{\dagger}}$ denotes the Moore-Penrose inverse of ${\boldsymbol{C}}$.
Then

1.

${{\boldsymbol{\theta}}_{t}^{{\scriptscriptstyle\boldsymbol{\|}}}={\boldsymbol{\theta}}_{0}^{{\scriptscriptstyle\boldsymbol{\|}}}}$ (surely) for all $t\geq 0$;

2.

${\underset{t\to\infty}{\mathrm{limsup}}\,\mathbb{E}\big[\|{\boldsymbol{\theta}}_{t}^{\scriptscriptstyle\boldsymbol{\perp}}-{\boldsymbol{\theta}}^{*{\scriptscriptstyle\boldsymbol{\perp}}}\|^{2}\big]}$ is finite if and only if $\eta\leq\eta^{*}_{\mathrm{var}}$;

3.

${\underset{t\to\infty}{\lim}\mathbb{E}\big[\|{\boldsymbol{\theta}}_{t}^{\scriptscriptstyle\boldsymbol{\perp}}-{\boldsymbol{\theta}}^{*{\scriptscriptstyle\boldsymbol{\perp}}}\|^{2}\big]=0}$ if $\eta<\eta^{*}_{\mathrm{var}}$.
```

> [!notation]
> - $Q$ — the matrix that propagates the second moment of the linearized dynamics from one step to the next.

## Proof

In the source, Appendix B.8. The second moment of the linearized dynamics is propagated by the matrix $Q(\eta,B) = I - 2\eta C + \eta^2 D$, and the stability condition is that $Q$ not increase the Frobenius norm of any positive semidefinite second-moment matrix. The source reduces this constrained problem to an ordinary eigenvalue problem for a sum of symmetric Kronecker products (its Theorem 14, proved in Appendix C), and shows that the condition is equivalent to $\eta \le 2/\lambda_{\max}(C^{+}D)$.

## Remarks

- The source writes the mixture weight as `p`, which is $\rho$ here because $p$ is the number of parameters in this wiki. It writes the trajectory as `θ_t` and its components in the null space and the orthogonal complement as `θ_t^∥` and `θ_t^⊥`; the deviation $u_t$ of the linearized dynamics is that trajectory measured from the minimum.
- For $B = n$ the threshold is $2/\lambda_{\max}(H)$, the stability threshold of [[Gradient descent (definition)|gradient descent]] on a quadratic, which the source derives as a special case in Appendix J. Since $\eta^\star_{\mathrm{var}}$ is non-decreasing in $B$, the threshold of any mini-batch is at most that value.
- The theorem is about the linearized dynamics, not about the run. An unstable minimum makes the linearization diverge, but the nonlinear iterates can leave the minimum for another point of lower generalized sharpness; the source says so and leaves open whether stochastic gradient descent has the stabilizing mechanism that has been shown for gradient descent at the [[Edge of stability]].
- At an interpolating minimum the component in the null space stays fixed, so a statement about stability is a statement about the other directions. The source states the same result for the broader class of regular minima, in which the per-sample gradients need not vanish, and then only the orthogonal component is stable: the iterates perform a random walk in the null space.
- The setting names no model system or architecture because the theorem is about any twice differentiable objective and any per-sample Hessians. The data and the target enter only through the Hessians, and the result holds at every sample size, dimension and number of parameters.