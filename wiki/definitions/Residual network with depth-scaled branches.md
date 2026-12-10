---
type: definition
kind: object
summary: A residual network whose branches are scaled by a constant over the depth and the square root of the width, so that the state keeps its norm through the layers.
axis: architecture
source: "[[du2019gradient]]"
locator: "Section 3.3, Equation (3)"
review: draft
---

A **residual network with depth-scaled branches** has $L-1$ hidden layers of equal width $m$ and a linear output layer. Its state is $x^{(0)} = x$, and

$$x^{(1)} = \sqrt{\frac{\kappa_\varphi}{m}}\, \varphi\bigl(W^{(1)} x\bigr), \qquad x^{(l)} = x^{(l-1)} + \frac{c_{\mathrm{res}}}{(L-1)\sqrt{m}}\, \varphi\bigl(W^{(l)} x^{(l-1)}\bigr) \quad \text{for } l = 2, \dots, L-1,$$

with output $f(x; \theta) = a^\top x^{(L-1)}$, where $W^{(1)} \in \mathbb{R}^{m \times d}$, $W^{(l)} \in \mathbb{R}^{m \times m}$ for $l \ge 2$, $a \in \mathbb{R}^m$, and $c_{\mathrm{res}} \in (0, 1)$ is a constant. Every layer is skipped over: each layer adds its branch to the state it was given.

> [!notation]
> - $c_{\mathrm{res}}$ — the scale of the residual branch, a constant between zero and one.
> - $\kappa_\varphi$ — the normalization constant of the activation, the inverse of the second moment of $\varphi$ at a standard normal argument.
> - $a$ — the weights of the linear output layer, a vector in $\mathbb{R}^m$.

```quote
We use the same notations as the multilayer fully connected neural networks.
We define the prediction recursively.

$\displaystyle\mathbf{x}^{(1)}$
$\displaystyle=\sqrt{\frac{c_{\sigma}}{m}}\sigma\left(\mathbf{W}^{(1)}\mathbf{x}\right),$

$\displaystyle\mathbf{x}^{(h)}$
$\displaystyle=\mathbf{x}^{(h-1)}+\frac{c_{res}}{H\sqrt{m}}\sigma\left(\mathbf{W}^{(h)}\mathbf{x}^{(h-1)}\right)$

$\displaystyle~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\text{ for }2\leq h\leq H,$

$\displaystyle f_{res}(\mathbf{x},\mathbf{\theta})$
$\displaystyle=\mathbf{a}^{\top}\mathbf{x}^{(H)}$
```

## Remarks

- The source calls this architecture ResNet, and notes that it differs from the standard residual network in having a skip connection at every layer rather than every second layer (Section 3.3, footnote 4). It studies this form for ease of analysis and says the analysis generalizes to skip connections every two or more layers.
- The source counts the depth as the number $H$ of hidden layers; here it is $L$, counting the output layer, so its $H$ is $L - 1$ and the branch scale $c_{\mathrm{res}}/(H\sqrt{m})$ is $c_{\mathrm{res}}/((L-1)\sqrt{m})$.
- The scale $1/(H\sqrt{m})$ is what keeps the required width polynomial in the depth: the source notes that a small initialization of the residual branch enforces it in practice (Section 3.3).
- The activation is $\varphi$ here and `\sigma` in the source, and $\kappa_\varphi$ is the source's `c_{\sigma}`.
