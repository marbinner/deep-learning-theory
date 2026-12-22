---
type: assumption
summary: Stochastic gradient descent is replaced by the stochastic differential equation whose drift is minus the gradient of the training loss and whose noise has the covariance of one step, at a fixed learning rate and batch size.
axis: algorithm
source: "[[chen2023stochastic]]"
locator: "Section 4, Eq. (3), and Appendix D.1"
uses: ["[[Gradient noise covariance]]", "[[Stochastic gradient descent (definition)]]"]
review: draft
---

The parameters do not follow [[Stochastic gradient descent (definition)|stochastic gradient descent]] itself. They follow the stochastic differential equation

$$\mathrm{d}\theta_t=-\nabla_\theta\mathcal{L}(\theta_t)\,\mathrm{d}t+\sqrt{\frac{\eta}{B}}\;C(\theta_t)^{1/2}\,\mathrm{d}Z_t ,$$

where $C(\theta)$ is the [[Gradient noise covariance|gradient noise covariance]], the learning rate $\eta$ and the batch size $B$ are fixed, and $t$ is the number of steps times $\eta$. The **diffusion matrix** of the equation is

$$D(\theta)=\frac{\eta}{2B}\,C(\theta).$$

```quote
This motivates studying the SDE, which we refer to as stochastic gradient flow (SGF), [...] The drift term of this SDE is the negative full-batch gradient $-\nabla\mathcal{L}(\theta_{t})$, while the diffusion is determined by a spatially-dependent diffusion matrix [...] Although this SDE cannot be interpreted as the continuous-time limit of SGD, it matches the first and second moments of the SGD process.
```

> [!notation]
> - $Z_t$ — a standard Wiener process in $\mathbb{R}^p$.
> - $D(\theta)$ — the diffusion matrix: half the covariance of the noise per unit of time.

## Remarks

- This is a model of the algorithm, not a limit of it. The noise term keeps the factor $\sqrt{\eta/B}$, and it vanishes in the limit $\eta\to0$ in which the drift becomes exact. It is the first-order [[Stochastic modified equation|stochastic modified equation]]. In what sense and for how long that equation is close to the iterates is on [[Stochastic differential equation approximations of SGD]].
- The batches are drawn with replacement.
- If every gradient $\nabla_\theta\ell_i$ is Lipschitz and bounded, every affine [[Invariant set of stochastic gradient descent|invariant set of stochastic gradient descent]] is also preserved by this equation (Proposition 4.1, proof in Appendix C.2).
- The source calls the equation stochastic gradient flow. Other papers use that name for other equations.
