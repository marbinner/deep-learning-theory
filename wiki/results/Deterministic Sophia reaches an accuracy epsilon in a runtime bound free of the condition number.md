---
type: result
summary: The deterministic version of Sophia that preconditions by the full Hessian and clips in the eigenspace reaches a loss within epsilon of the minimum of a strictly convex loss in a number of steps that does not depend on the condition number.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2024sophia]]"
locator: "Theorem 4.3"
assumes: ["[[The training objective is strictly convex with a unique minimizer]]", "[[The Hessian changes by at most a factor of two within a ball]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Second-order optimization in deep learning]]"]
review: draft
---

Let the training objective $\mathcal{L}$ be [[The training objective is strictly convex with a unique minimizer|twice continuously differentiable and strictly convex]], with minimizer $\theta^\star$, and [[The Hessian changes by at most a factor of two within a ball|the Hessian change by at most a factor of two within a ball of radius $r$]]. The deterministic Sophia iteration with the full Hessian as pre-conditioner, in which each step rotates the Newton step into the eigenbasis of the Hessian at $\theta_t$, clips each coordinate there to absolute value at most $\rho$, and rotates back,

$$\theta_{t+1} = \theta_t - \eta \, Q_t^\top \operatorname{clip}\bigl( Q_t \, H(\theta_t)^{-1} \nabla_\theta \mathcal{L}(\theta_t),\, \rho \bigr),$$

with $H(\theta_t) = Q_t^\top \Sigma_t Q_t$ an eigendecomposition of the Hessian at $\theta_t$, with step size $\eta = 1/2$ and any clip threshold $\rho \le r / (2\sqrt{d})$, reaches a loss within $\varepsilon$ of the minimum in

$$T \lesssim d \cdot \frac{\mathcal{L}(\theta_0) - \min \mathcal{L}}{\mu r^2} + \log \frac{\mu r^2}{32 d \varepsilon}$$

steps, where $\mu$ is the smallest eigenvalue of the Hessian at $\theta^\star$ and $d$ the number of parameters. The bound does not depend on the condition number of the loss, in contrast to the usual dependence on the largest curvature in the analysis of gradient descent, and after the burn-in term the error decays exponentially fast, which the source proves under the condition $\eta \rho \le r/\sqrt{d}$ of its Lemma D.11.

```quote
Under Assumption 4.1 and Assumption 4.2, let $\eta=1/2,\rho=\frac{R}{2\sqrt{d}}$, the update in Equation 16 reaches a loss at most $\epsilon$ in $T\lesssim d\cdot\frac{L(\theta_{0})-\min L}{\mu R^{2}}+\ln\frac{\mu R^{2}}{32d\epsilon}$ steps.
```

> [!notation]
> - $\operatorname{clip}$ — the coordinate-wise clip: each entry of a vector is replaced by the entry of $\{-\rho, \dots, \rho\}$ nearest to it.
> - $\rho$ — the clip threshold: the largest absolute value that each coordinate of the update may take in the eigenbasis of the Hessian.
> - $Q_t$ — the matrix that transforms a vector into the eigenbasis of the Hessian at $\theta_t$; the source writes `V_t`, and uses it into the eigenbasis and its transpose back.
> - $T$ — the number of steps until the loss is within $\varepsilon$ of the minimum.
> - $\varepsilon$ — the accuracy of the loss: the distance of $\mathcal{L}(\theta_t)$ from $\min \mathcal{L}$ that the iteration reaches. The source writes it `ε`.

## Proof

In the source, Appendix D, as a combination of its Lemmas D.9 to D.11: the first phase decreases the loss to $\mu \rho^2 / 8$ in a burn-in time, and the second decays the error exponentially under the condition $\eta \rho \le r/\sqrt{d}$ of Lemma D.11.

## Remarks

- The source writes the objective as `L`, the accuracy as `ε`, the clip threshold as `ρ` and the eigenvector matrix as `V_t`; this note writes $\mathcal{L}$, $\varepsilon$ and $Q_t$. The theorem states the bound for the one pair $\eta = 1/2$, $\rho = r/(2\sqrt{d})$ in this note's notation, the source's $R/(2\sqrt{d})$; the lemmas the proof rests on hold for every $\rho \le r/(2\sqrt{d})$ (Lemma D.9) and every $\eta, \rho > 0$ with $\eta \rho \le r/\sqrt{d}$ (Lemmas D.10 and D.11), which the theorem's pair satisfies with equality on the second condition.
- The result is about the deterministic version of the iteration, with the full Hessian as pre-conditioner and clipping in the eigenspace of the Hessian; the source says it uses the full Hessian because a diagonal pre-conditioner cannot always work for general functions, which may not have any alignment with the natural coordinate system (Section 4). It does not cover the stochastic algorithm with the diagonal Hessian estimate and per-coordinate clipping that is trained ([[Sophia]]).
- The bound has the dimension-dependent burn-in term $d \cdot (\mathcal{L}(\theta_0) - \min \mathcal{L}) / (\mu r^2)$ before the exponential decay; what it removes is the dependence on the condition number, not every dependence on the spectrum.
- The source contrasts it with the condition-number dependence of the convergence rate of simplified Adam on quadratic losses (its Appendix D.1).
