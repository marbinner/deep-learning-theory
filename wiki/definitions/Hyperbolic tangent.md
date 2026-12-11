---
type: definition
kind: object
family: activation
formula: "\\tanh(x) = \\frac{\\mathrm{e}^{x} - \\mathrm{e}^{-x}}{\\mathrm{e}^{x} + \\mathrm{e}^{-x}}"
smooth: yes
monotone: yes
bounded: yes
positively-homogeneous: no
polynomial: no
gated: no
summary: "The hyperbolic tangent, the smooth, odd activation that maps its input to the interval between minus one and one."
axis: architecture
source: "[[deryck2021approximation]]"
locator: "Section 2.3, Eq. (14)"
review: draft
---

**The hyperbolic tangent** is the activation

$$\varphi(x) = \tanh(x) = \frac{\mathrm{e}^{x} - \mathrm{e}^{-x}}{\mathrm{e}^{x} + \mathrm{e}^{-x}},$$

applied elementwise to the pre-activation of a unit. It is smooth and odd, $\varphi(-x) = -\varphi(x)$, and it increases strictly from $-1$ to $1$, so it saturates at both ends and its gradient vanishes for inputs of large magnitude.

```quote
In this work, we will focus on neural networks which use the hyperbolic tangent as activation function, defined by

$$\sigma(x)\mathrel{\mathop{\ordinarycolon}}=\tanh(x)=\frac{e^{x}-e^{-x}}{e^{x}+e^{-x}}\quad\text{for }x\in\mathbb{R}.$$

[...] We will refer to these networks as tanh neural networks.
```

## Remarks

- The source writes the activation as `\sigma`; this wiki writes the activation as $\varphi$ and reserves $\sigma$ for a standard deviation.
- The source notes that the logistic sigmoid is a shifted and scaled version of the hyperbolic tangent: the hyperbolic tangent is applied to half the input, and the result is shifted by one and halved.
