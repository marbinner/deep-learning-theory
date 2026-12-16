---
type: result
summary: The indicator of the unit ball in d dimensions is approximated to squared error delta by a three-layer network of width of order d squared over the square root of delta, for every continuous distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[safran2017depth]]"
locator: "Theorem 2"
assumes: ["[[Indicator of an ellipsoid]]", "[[Universal activation]]", "[[Inputs with a density]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation]]"]
review: draft
---

Let the activation $\varphi$ be [[Universal activation|universal]] with constant $\kappa$, and let $f^\star$ be the [[Indicator of an ellipsoid|indicator of the unit ball]] in $\mathbb{R}^d$. Then for every accuracy $\delta > 0$ and every density $\mu$ of a continuous probability distribution on $\mathbb{R}^d$ there is a constant $\chi$, which depends only on the distribution, and a function $f$ expressible by a three-layer network of width at most

$$\frac{2\kappa}{\sqrt{\delta}} \max\bigl\{2\chi d^2,\; 1\bigr\}$$

such that

$$\int_{\mathbb{R}^d} \bigl(f(x) - f^\star(x)\bigr)^2 \mu(x) \, \mathrm{d}x \le \delta .$$

```quote
Given $\delta>0$, for any activation function $\sigma$ satisfying
Assumption 1 in Eldan & Shamir (2016) and any continuous probability
distribution $\mu$ on $\mathbb{R}^{d}$, there exists a constant $c_{\sigma}$ dependent only on $\sigma$, a constant $c_{\mu}$ dependent only on $\mu$ and a function $g$ expressible by a 3-layer network of
width at most $\frac{2c_{\sigma}}{\sqrt{\delta}}\cdot\max\left\{2c_{\mu}d^{2},1\right\}$, such that the following holds:

$$\int_{\mathbb{R}^{d}}\left(g\left(\mathbf{x}\right)-\mathbbm{1}\left\{\left\|\mathbf{x}\right\|_{2}\leq 1\right\}\right)^{2}\mu\left(\mathbf{x}\right)d\mathbf{x}~\leq~\delta.$$
```

```figure
id: three-layer-ball-width
title: Width bound of the three-layer network against the dimension *d*
about: The width bound of Theorem 2 of Safran and Shamir, "Depth-Width Tradeoffs in Approximating Natural Functions with Neural Networks" (2017): a three-layer network approximates the unit ball indicator to squared error δ with width at most (2κ/√δ) max{2χd^2, 1}, where κ depends only on the activation and χ only on the distribution. Drawn for the input dimension d from 1 to 20, with the controls moving δ from 0.001 to 0.1, κ from 1 to 2 and χ from 0.01 to 0.5; at the defaults δ = 0.01, κ = 1 and χ = 0.05 the curve is flat at 20 until d = √10 and then grows as d^2 to 800 at d = 20.
x: input dimension *d* | 1 .. 20
y: width bound | 0 .. 1000
control: delta | accuracy *δ* | 0.001 .. 0.1 step 0.001 | 0.01
control: kappa | activation constant *κ* | 1 .. 2 step 0.1 | 1
control: chi | distribution constant *χ* | 0.01 .. 0.5 step 0.01 | 0.05
let: factor = 2 * kappa / sqrt(delta)
series: width bound | factor * max(2 * chi * x^2, 1)
rule: x = sqrt(1 / (2 * chi)) | crossover of the two terms
```

> [!notation]
> - $\mu$ — the density of the probability distribution under which the error is measured.
> - $\delta$ — the accuracy of the approximation.
> - $\chi$ — the constant of the bound that depends only on the distribution.

## Proof

In the source, Section 6.1. A two-layer network of the activation's units approximates the map $z \mapsto z^2$ on a bounded interval, by the assumption on the activation; applied to each coordinate and summed, it approximates $\lVert x \rVert^2$ to any accuracy, and a further layer applies a continuous approximation of the threshold $z \mapsto \mathbf{1}\{z \le 1\}$ to it. Composing the two gives the indicator of the ball, and the width is the number of units that the two univariate approximations need, which the source bounds by the formula above.

## Remarks

- The width is polynomial in the dimension and in the inverse square root of the accuracy, against the exponential width that [[The indicator of an ellipsoid needs exponentially many units in a two-layer network]] rules out for the two-layer network. The two statements together are the separation for this target.
- The statement holds for every continuous distribution, and the constant $\chi$ is where the distribution enters, through the mass it gives to a thin shell around the sphere on which the indicator jumps (the proof of the source, Section 6.1).
- The source states the result for the unit ball and notes that the same construction approximates the indicator of any ellipsoid, since $\lVert Ax + \omega \rVert$ is a composition of an affine map and a norm (Section 3).
- The statement is about approximation. The source's experiment, on data drawn in $\mathbb{R}^{100}$, is a separate observation about training, not a consequence of this theorem.
