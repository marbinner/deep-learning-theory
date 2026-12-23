---
type: assumption
aliases: [Smooth nonlinear activation in the sense of the state count]
summary: "The activation is real-analytic on the whole line and not affine, and it does not grow on both sides like one of the powers 3/2, 5/3, 7/4 and so on below two."
axis: architecture
review: draft
---

The activation $\varphi:\mathbb{R}\to\mathbb{R}$ is real-analytic: near every point it is the sum of its Taylor series. It is not of the form $\varphi(z)=\alpha z+\alpha'$. And there is no odd number $r\ge3$ for which $\lvert\varphi(z)\rvert\,\lvert z\rvert^{-2r/(r+1)}$ has finite limits different from zero both for $z\to\infty$ and for $z\to-\infty$.

> [!notation]
> - $\alpha$ — the slope of an affine function. $\alpha'$ is its value at zero.
> - $r$ — an odd number, which sets an excluded power.
> - $z$ — the input of the activation.

## Remarks

- **What it includes.** The hyperbolic tangent, the logistic function, softplus, GELU, swish, sine, the exponential function and every polynomial of degree two or more.
- **What it excludes.** The ReLU and its relatives, which are not analytic at zero, and affine functions. The excluded powers are $\frac{2r}{r+1}=\frac32,\frac53,\frac74,\ldots$, which are between $\frac32$ and two. We know of no activation in use that grows like this. Such functions exist. For $r=3$ let $\rho$ be an integral of $\sqrt{1+t^2}$ and let $\varphi$ be the function with $\varphi'(\rho(t))=\sqrt{1+t^2}$ for all $t$.

> [!notation]
> - $\rho$ — an increasing function from the line onto itself.
