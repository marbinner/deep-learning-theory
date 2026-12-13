---
type: definition
kind: object
family: activation
aliases: [ReLU6 activation, ReLU-6]
summary: "The rectifier capped at six, the activation that returns the positive part of its input up to a cap of six, written min(max(0, z), 6)."
axis: architecture
source: "[[daniely2020learning]]"
locator: "Section 2"
formula: "\\min(\\max(0, z), 6)"
smooth: no
monotone: yes
bounded: yes
positively-homogeneous: no
polynomial: no
gated: no
variant-of: "[[ReLU]]"
review: draft
---

The **ReLU6 activation** is the function

$$\varphi(z) = \min(\max(0, z), 6),$$

where $z$ is the pre-activation of a unit and $\varphi$ acts on each entry of a vector. It returns the positive part of its input, as the [[ReLU]] does, and caps it at $6$: it is the rectifier $\max(0, z)$ restricted to the interval $[0, 6]$, equal to zero on $(-\infty, 0]$, the identity on $[0, 6]$ and the constant $6$ on $[6, \infty)$. Its values lie in $[0, 6]$, so it is bounded, while the rectifier is not.

```quote
We train a neural-network with gradient-descent on the distribution $\mathcal{D}_{A}$. [...] Where $u^{(t)}_{i},b^{(t)}_{i}\in{\mathbb{R}}$, ${\mathbf{w}}^{(t)}_{i}\in{\mathbb{R}}^{n}$ and $\sigma$ denotes the ReLU6 activation $\sigma(x)=\min(\max(x,0),6)$.
```

> [!notation]
> - $z$ — the pre-activation of a unit: the real number to which the activation is applied.

## Remarks

- The source states the function once, as the activation $\sigma$ of the depth-two network it trains, and writes it as `$\sigma(x)=\min(\max(x,0),6)$` in its own notation, with the argument written $x$; this note writes the activation as $\varphi$ and the argument as the pre-activation $z$, and quotes the defining sentence unchanged. The source gives no name for the cap beyond "ReLU6" and no reason for the value $6$.
- The properties in the box are read off the formula and are not claims of the source; the source states none of them in words. The function is continuous but not differentiable at $z = 0$ and at $z = 6$, so it is not smooth; it is non-decreasing on the whole line, so it is monotone; its values lie in $[0, 6]$, so it is bounded; scaling the input does not scale the output by the same factor, so it is not positively homogeneous; and it is piecewise linear rather than a polynomial of its input, so `polynomial` is `no`. It is not a product of two projections of the input, so `gated` is `no`.
- The cap at $6$ is what separates it from the [[ReLU]]: both are zero on the negative half-line and the identity in the middle, but ReLU6 flattens at $6$ instead of growing without bound.