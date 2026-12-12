---
type: definition
kind: object
family: activation
summary: "The rectified linear unit, the activation that returns the positive part of its input."
aliases: [Rectified linear unit]
axis: architecture
source: "[[nair-hinton-2010]]"
locator: "Section 4"
formula: "\\max(0, z)"
smooth: no
monotone: yes
bounded: no
positively-homogeneous: yes
polynomial: no
gated: no
review: draft
---

The **rectified linear unit** (ReLU) is the activation function $\varphi(z) = \max(0, z)$: it returns its input when that is positive and zero otherwise, applied to each entry of a vector. [[nair-hinton-2010|Nair and Hinton 2010]] use it as the deterministic, noise-free version of their noisy rectified linear unit, the hidden unit of a restricted Boltzmann machine, and take its gradient to be $0$ for $z \le 0$ and $1$ for $z > 0$. The paper credits the earlier use of the $\max(0, x)$ nonlinearity, and the name "positive part", to Jarrett et al. 2009. Its graph is two straight pieces meeting at the origin, so it is positively homogeneous and unbounded above, and it is not differentiable at zero.

```quote
The discriminative models use the deterministic version of NReLUs that implement the function y=max(0, x). For backpropagation, we take the gradient of this function to be 0 when x≤0 and 1 when x >0 (i.e. we ignore the discontinuity at x= 0).
```

> [!notation]
> - $z$ — one input to the activation function: a real number.

## Remarks

- The paper's noisy version adds zero-mean Gaussian noise to the input before rectifying it, and its deterministic version is the unit defined here (Section 2 and Section 4).
- The function is piecewise linear rather than a polynomial of its input: on the negative half-line it is the zero function and on the positive half-line it is the identity.
- The value at zero is $0$, and the right derivative there is $1$ while the left derivative is $0$; the paper takes the gradient at zero to be $0$.