---
type: result
summary: For a one-dimensional quadratic with two symmetric per-example losses, the second-order stochastic modified equation is an Ornstein–Uhlenbeck process whose mean decays to the minimum and whose variance rises to a positive limit.
rigor: heuristic
provenance: published
source: "[[li2017stochastic]]"
locator: "Section 3.1 and Appendix D.1, Eq. (69)"
assumes: ["[[Quadratic loss around a minimum with zero loss]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization]
shows: ["[[Descent-fluctuation transition]]"]
about: ["[[Stochastic differential equation approximations of SGD]]"]
review: draft
---

Take $n=2$, $p=1$ and the objective $\mathcal{L}(\theta)=\theta^2$ with per-example losses $\ell_1(\theta)=(\theta-1)^2-1$ and $\ell_2(\theta)=(\theta+1)^2-1$, so that $\mathcal{L}=(\ell_1+\ell_2)/2$. The [[gradient noise covariance]] is the constant $C=4$. Under [[Small constant learning rate|a small constant learning rate]] and the [[Quadratic loss around a minimum with zero loss|quadratic loss]] condition, the [[stochastic modified equation]] of order two is

$$d\tilde\theta_t=-2(1+\eta)\tilde\theta_t\,dt+2\sqrt{\eta}\,dZ_t,\qquad \tilde\theta_0=\theta_0,$$

an Ornstein–Uhlenbeck process with

$$\tilde\theta_t\sim\mathcal{N}\Bigl(\theta_0 \exp\bigl(-2(1+\eta)t\bigr),\ \frac{\eta}{1+\eta}\bigl(1-\exp\bigl(-4(1+\eta)t\bigr)\bigr)\Bigr).$$

The mean decays to $0$ at rate $2(1+\eta)$ and the variance rises from $0$ to the limit $\eta/(1+\eta)$. The standard deviation of the solution equals the distance of its mean from the minimum at

$$t_{\mathrm{c}}=\frac{1}{4(1+\eta)}\log\Bigl(1+\frac{\eta+1}{\eta}\theta_0^2\Bigr);$$

before $t_{\mathrm{c}}$ descent dominates, and after it the fluctuations do. That passage is the [[descent-fluctuation transition]].

> [!notation]
> - $t_{\mathrm{c}}$ — the time at which the standard deviation of the iterates equals the distance of their mean from the minimum.

```quote
Let $n=2$, $d=1$ and set $f(x)=x^{2}$ with $f_{1}(x)=(x-1)^{2}-1$ and $f_{2}(x)=(x+1)^{2}-1$. Then, the SME (7) for the SGD iterations on this objective is (see SM. D.1) $$dX_{t}=-2(1+\eta)X_{t}dt+2\sqrt{\eta}dW_{t},$$ with $X_{0}=x_{0}$. This is the well-known Ornstein-Uhlenbeck process Uhlenbeck & Ornstein (1930), which is exactly solvable (see SM. B.3), yielding the Gaussian distribution $$X_{t}\sim\mathcal{N}(x_{0}e^{-2(1+\eta)t},\tfrac{\eta}{1+\eta}(1-e^{-4(1+\eta)t})).$$ We observe that $\mathbb{E}X_{t}=x_{0}e^{-2(1+\eta)t}$ converges exponentially to the optimum $x=0$ with rate $-2(1+\eta)$ but $\text{Var}X_{t}={\eta}\left(1-e^{-4(1+\eta)t}\right)/{(1+\eta)}$ increases from $0$ to an asymptotic value of $\eta/(1+\eta)$. The separation $t^{*}$ between the descent phase and the fluctuations phase is given by $\mathbb{E}X_{t^{*}}=\sqrt{\text{Var}X_{t^{*}}}$, whose solution is $$t^{*}=\tfrac{1}{4(1+\eta)}\log(1+\tfrac{\eta+1}{\eta}x_{0}^{2})$$
```

## Derivation

The source derives the second-order equation for this objective in Appendix D.1 and solves it as an Ornstein–Uhlenbeck process in Appendix B.3. Substituting the rate $2(1+\eta)$, the mean $0$ and the diffusion coefficient $2\sqrt{\eta}$ into the solution of the Ornstein–Uhlenbeck equation gives the mean and variance above; the transition time solves the equality of the mean and the standard deviation, $\mathbb{E}\tilde\theta_t=\sqrt{\operatorname{Var}\tilde\theta_t}$.

## Remarks

- The source writes the parameter as `x`, the objective as `f`, its per-example terms as `f_1` and `f_2`, the initial value as `x_0` and the transition time as `t^*`; they are $\theta$, $\mathcal{L}$, $\ell_1$, $\ell_2$, $\theta_0$ and $t_{\mathrm{c}}$ here.
- The statement is about the modified equation, not about the iteration: the equation approximates the distribution of the iterates only weakly, to the order that [[The stochastic modified equation is a weak approximation of SGD|the approximation theorem]] states. The source compares the predicted mean and variance with 5000 runs of SGD at learning rate $5\times10^{-3}$ and marks the predicted transition step on fifty sample paths (Figure 1).
- The variance limit $\eta/(1+\eta)$ is of order $\eta$ for a small learning rate, the scale that the general theory gives for the fluctuation phase.
