---
type: assumption
aliases: [Bounded holomorphic activation, Activation holomorphic in a strip]
summary: "The activation is real on the real line and extends to the complex numbers near it as a holomorphic function that is bounded together with its derivative."
axis: architecture
review: draft
---

The activation $\varphi$ is real on the real line. It extends to a holomorphic function on the strip of the complex numbers $z$ with $\lvert\operatorname{Im}z\rvert<\tau$, and there

$$\lvert\varphi(z)\rvert\le c_0,\qquad\lvert\varphi'(z)\rvert\le c_1 .$$

> [!notation]
> - $\tau$ — the half width of the strip.
> - $c_0$ — a bound on the activation in the strip.
> - $c_1$ — a bound on its derivative in the strip.
> - $z$ — a complex number, the input of the activation.
> - $\operatorname{Im}$ — the imaginary part of a complex number.

## Remarks

- **What it includes.** The hyperbolic tangent has its nearest poles at $\pm\mathrm{i}\pi/2$. For $\tau=\pi/4$ the condition holds with $c_0=1$ and $c_1=2$, because $\tanh z$ has the absolute value one where $\operatorname{Im}z=\pm\pi/4$ and is smaller in between, and $1-\tanh^2z$ is at most two in absolute value where $\lvert\tanh z\rvert\le1$. The logistic function is a shifted and rescaled hyperbolic tangent. The error function, the sine and a Gaussian bump satisfy the condition for every $\tau$, with constants that grow with $\tau$.
- **What it excludes.** The ReLU is not analytic at zero. Softplus, GELU and polynomials that are not constant are analytic near the real line but not bounded there.
