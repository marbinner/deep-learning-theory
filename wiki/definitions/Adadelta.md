---
type: definition
kind: procedure
family: optimizer
summary: "An adaptive optimizer that scales each coordinate's step by running averages of squared gradients and of squared updates, with no learning rate."
axis: algorithm
source: "[[zeiler2012adadelta]]"
locator: "Section 3, Equations (8)–(14), and Algorithm 1"
variant-of: "[[AdaGrad (definition)]]"
order: first
adaptive: yes
momentum: none
decoupled-weight-decay: no
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**Adadelta** is an adaptive optimizer that gives each coordinate a step size of its own, set by an exponentially decaying average of the squared gradients over a window, and replaces the global learning rate of [[AdaGrad (definition)|AdaGrad]] by the root mean square of the recent parameter updates. With $g_t$ the gradient of the loss at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], decay rate $\rho \in [0, 1)$ and constant $\xi > 0$, it starts from $\nu_0 = u_0 = 0$ and iterates

$$\nu_t = \rho \, \nu_{t-1} + (1 - \rho) \, g_t^2, \qquad \Delta\theta_t = -\frac{\sqrt{u_{t-1} + \xi}}{\sqrt{\nu_t + \xi}} \, g_t, \qquad u_t = \rho \, u_{t-1} + (1 - \rho) \, \Delta\theta_t^2, \qquad \theta_{t+1} = \theta_t + \Delta\theta_t,$$

where the squares, the square roots and the division act on each coordinate. The denominator is the root mean square of the recent gradients and the numerator that of the recent updates, so that the step carries the units of the parameter; no learning rate is chosen by hand.

```quote
Since the RMS of the previous gradients is already represented in the denominator in Eqn. 10 we considered a measure of the $\Delta x$ quantity in the numerator. $\Delta x_{t}$ for the current time step is not known, so we assume the curvature is locally smooth and approximate $\Delta x_{t}$ by compute the exponentially decaying RMS over a window of size $w$ of previous $\Delta x$ to give the ADADELTA method:

$$\Delta x_{t}=-\frac{\text{RMS}[\Delta x]_{t-1}}{\text{RMS}[g]_{t}}\;g_{t}$$

(14)

where the same constant $\epsilon$ is added to the numerator RMS as well. This constant serves the purpose both to start off the first iteration where $\Delta x_{0}=0$ and to ensure progress continues to be made even if previous updates become small.
```

> [!notation]
> - $\nu_t$ — the exponentially decaying average of the squared gradients up to step $t$.
> - $u_t$ — the exponentially decaying average of the squared updates up to step $t$.
> - $\Delta\theta_t$ — the change of the parameters at step $t$.
> - $\rho$ — the decay rate of the running averages of the squared gradients and of the squared updates.
> - $\xi$ — the constant added under the square roots to condition them.

## Remarks

- The source writes the parameters as `x`, the update as `\Delta x_t`, the two averages as `E[g^2]_t` and `E[\Delta x^2]_t`, the decay rate as `\rho` and the constant as `\epsilon`; this note writes the parameters as $\theta$, the update as $\Delta\theta_t$, the averages as $\nu_t$ and $u_t$, and the constant as $\xi$, as the wiki does elsewhere.
- The source adds the same constant to both root mean squares, so the numerator is $\sqrt{u_{t-1} + \xi}$ and the denominator $\sqrt{\nu_t + \xi}$; it serves to start the first step, at which $u_0 = 0$, and to keep the step from vanishing when the past updates become small (Section 3.2).
- The update uses the average of the squared updates at step $t-1$ in the numerator, which lags one step behind the denominator. The source notes that this makes the method robust to large sudden gradients: they raise the denominator before the numerator can react (Section 3.2).
- The source reports $\rho = 0.95$ and $\xi = 10^{-6}$ in its experiments, and its Table 2 varies them over $\rho \in \{0.9, 0.95, 0.99\}$ and $\xi \in \{10^{-2}, 10^{-4}, 10^{-6}, 10^{-8}\}$ with little change in the MNIST test error after 6 epochs (Sections 4.1 and 4.2).
- The method is derived from AdaGrad to remove two drawbacks of it: the continual decay of the accumulated sum of squared gradients, which this method replaces by a windowed average, and the need for a manually selected global learning rate, which the root mean square of the past updates replaces (Section 3).
- The source describes the numerator as an acceleration term that accumulates previous gradients over a window as in momentum, but the numerator is the root mean square of past updates rather than a velocity added to the current gradient: past gradients enter the step only through averages of their squares, in the numerator's average of squared updates and in the denominator's average of squared gradients, so the note records no momentum term on the gradient.
- No weight decay appears in the update, and the two averages are the only state the method keeps, one tensor of the size of the parameters each.
