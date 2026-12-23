---
type: assumption
aliases: [Real-analytic nonlinear activation]
summary: "The activation is the sum of its Taylor series near every point of the line, and it is not of the form slope times input plus constant."
axis: architecture
review: draft
---

The activation $\varphi:\mathbb{R}\to\mathbb{R}$ is real-analytic: near every point of the line it is the sum of its Taylor series. And it is not affine: there are no numbers $\alpha$ and $\alpha'$ with $\varphi(z)=\alpha z+\alpha'$ for all $z$.

> [!notation]
> - $\alpha$ — the slope of an affine function. $\alpha'$ is its value at zero.
> - $z$ — the input of the activation.

## Remarks

- **What it includes.** The hyperbolic tangent, the logistic function, softplus, GELU, swish, sine, the exponential function and every polynomial of degree two or more.
- **What it excludes.** The ReLU and its relatives, which are not analytic at zero. Also functions with derivatives of all orders that are affine on an interval: an analytic function that is affine on an interval is affine everywhere.
