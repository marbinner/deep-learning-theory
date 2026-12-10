---
type: result
summary: Adam and Adagrad with suitable step sizes reach a critical point at a rate that decays like the inverse square root of the number of steps up to a logarithm.
rigor: proved
kind: theorem
provenance: published
source: "[[defossez2020simple]]"
locator: "Theorems 1-4"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Adam]]"]
assumes: ["[[Smooth stochastic objective with almost surely bounded gradients]]", "[[Adam]]"]
independent-of: [data, target, architecture, initialization]
review: draft
---

[[defossez2020simple]] prove that the iterates of Adagrad and of [[Adam]] reach a critical point of a non-convex objective under [[Smooth stochastic objective with almost surely bounded gradients|a smooth objective bounded below with almost surely bounded stochastic gradients]]. Let $N$ be the number of steps and $\tau$ a step sampled with the law of the source (uniform when there is no momentum, and rarely the last steps when there is). Then:

- **Adagrad** ($\beta_2 = 1$, no momentum, constant step size $\alpha$): for any $N$,
$$\mathbb{E}\bigl[\lVert \nabla \mathcal{L}(\theta_\tau) \rVert^2\bigr] \le \frac{2G\,(\mathcal{L}(\theta_0) - \mathcal{L}_\star)}{\alpha \sqrt{N}} + \frac{1}{\sqrt{N}}\bigl(4pG^2 + \alpha pGU\bigr)\log\Bigl(1 + \frac{NG^2}{\xi}\Bigr),$$
which decays like the inverse square root of the number of steps up to a logarithm.
- **Adam** ($0 < \beta_2 < 1$, no momentum, step size $\alpha_n = \alpha\sqrt{(1 - \beta_2^n)/(1 - \beta_2)}$): for any $N$,
$$\mathbb{E}\bigl[\lVert \nabla \mathcal{L}(\theta_\tau) \rVert^2\bigr] \le \frac{2G\,(\mathcal{L}(\theta_0) - \mathcal{L}_\star)}{\alpha N} + E\Bigl(\frac{1}{N}\log\Bigl(1 + \frac{G^2}{(1-\beta_2)\xi}\Bigr) - \log(\beta_2)\Bigr), \quad E = \frac{4pG^2}{\sqrt{1-\beta_2}} + \frac{\alpha pGU}{1-\beta_2},$$
which has the same shape with the second-moment decay in the constants.
- **With heavy-ball momentum** the same holds for both methods ($\beta_1 < \beta_2$ for Adam, any $\beta_1 < 1$ for Adagrad), each with $\tilde N = N - \beta_1/(1-\beta_1)$ in place of $N$; only Adam's step size carries the extra factor, $\alpha_n = \alpha(1-\beta_1)\sqrt{(1 - \beta_2^n)/(1 - \beta_2)}$, while Adagrad keeps the constant $\alpha_n = \alpha$. The dependence on the momentum decay rate is $(1-\beta_1)^{-1}$ for both, against $(1-\beta_1)^{-3}$ in the previous bound for Adagrad and $(1-\beta_1)^{-5}$ in the previous bound for Adam.

```quote
Given the assumptions from Section 2.3, the iterates $x_{n}$ defined in Section 2.2 with hyper-parameters verifying $\beta_{2}=1$, $\alpha_{n}=\alpha$ with $\alpha>0$ and $\beta_{1}=0$, and $\tau$ defined by (9), we have for any $N\in\mathbb{N}^{*}$, [...] Given the assumptions from Section 2.3, the iterates $x_{n}$ defined in Section 2.2 with hyper-parameters verifying $0<\beta_{2}<1$, $\alpha_{n}=\alpha\sqrt{\frac{1-\beta_{2}^{n}}{1-\beta_{2}}}$ with $\alpha>0$ and $\beta_{1}=0$, and $\tau$ defined by (9), we have for any $N\in\mathbb{N}^{*}$, [...]
```

> [!notation]
> - $N$ — the number of optimization steps.
> - $\tau$ — the step at which the gradient norm is measured, sampled with the law of the source.
> - $E$ — the constant of the Adam bound, built from the problem constants and the second-moment decay rate.
> - $\tilde{N}$ — the number of steps $N$ less the correction $\beta_1/(1-\beta_1)$ of the momentum.
> - $\alpha$ — the global step size of the optimizer; the source writes it `$\alpha$` and the step at step $n$ as `$\alpha_{n}$`.

## Proof

The source proves the four theorems in its Section 5 (no momentum) and Appendix A.6 (momentum), by a unified argument that bounds one coordinate at a time: either the gradient of a coordinate is small, or the loss decreases by a computable amount in that coordinate. The bound grows with the number of parameters because the argument is applied once per coordinate; the source notes that the scalar version of Adagrad does not have this dependence.

## Remarks

- The theorem is about the expected squared norm of the gradient at a randomly chosen iterate, not about the distance to a minimizer and not about which solution a non-convex objective reaches.
- The assumptions are strong: the sup-norm bound on the stochastic gradients is almost sure and uniform in the parameters, which the source itself calls a strong assumption; it holds for example for logistic regression without weight penalty on bounded inputs.
- The best rate is reached only with the step sizes the theorem names: Adam with a step size that decays like the inverse square root of the number of steps and a second-moment decay that grows like $1 - 1/N$; with the default parameters ($\beta_2 = 0.999$, constant step size) the bound is large and the source states that Adam does not converge, which it contrasts with the practical success of the method.
- The source writes the objective `F`, its smallest value `F_{*}`, the gradient bound `R`, the smoothness constant `L` and the stability constant `\epsilon`; this wiki writes the objective and its smallest value as in [[Notation for losses and risks]], the gradient bound as $G$ as in [[Smooth stochastic objective with almost surely bounded gradients]], the smoothness constant as $U$ and the stability constant as $\xi$, and declares $N$, $\tau$, $E$ and $\tilde{N}$ here.