---
type: definition
kind: object
family: activation
summary: "The softsign, the smooth activation that is its input divided by one plus the absolute value of that input, whose values lie between minus one and one."
axis: architecture
source: "[[zhang2024deep]]"
locator: "Section 2.3"
formula: "\\frac{z}{1 + \\lvert z \\rvert}"
smooth: no
monotone: yes
bounded: yes
positively-homogeneous: no
polynomial: no
gated: no
review: draft
---

**The softsign** is the activation

$$\varphi(z) = \frac{z}{1 + \lvert z \rvert},$$

where $z$ is the pre-activation of a unit. The source lists it among the S-shaped activation functions and writes it in this form; its values lie between $-1$ and $1$, approaching each end as $z$ goes to the corresponding end of the line without reaching it, and it increases strictly from $-1$ to $1$.

```quote
The final category is primarily composed of S-shaped activation functions with particular regularity [...] For the last 6 activation functions, $\mathtt{Arctan}$ is the inverse tangent function and the other 5 activation functions are given by

$${\mathtt{Sigmoid}}(x)=\frac{1}{1+e^{-x}},\qquad{\mathtt{Tanh}}(x)=\frac{e^{x}-e^{-x}}{e^{x}+e^{-x}},\qquad{\mathtt{Softsign}}(x)=\frac{x}{1+|x|},$$
```

> [!notation]
> - $z$ — the pre-activation of a unit: the real number to which the activation is applied.

## Remarks

- The source writes the function as `Softsign(x)` in its argument `x`; this note writes the activation as $\varphi$, the wiki's symbol for an activation, and calls the argument the pre-activation $z$.
- The function is not smooth in the sense of the property `smooth`: it is differentiable everywhere, with derivative $1/(1 + \lvert z \rvert)^2$, but that derivative is not differentiable at zero: from the left of zero the second derivative is $-2/(1 - z)^3$ and from the right it is $2/(1 + z)^3$, so the function is not twice differentiable there. It is therefore not infinitely differentiable at zero, as the [[ELU]] is not.
- It is strictly increasing, since its derivative $1/(1 + \lvert z \rvert)^2$ is positive everywhere, and it is bounded: its values lie in the interval from $-1$ to $1$, approaching each end as $z$ goes to the corresponding end of the line without reaching it.
- It is not positively homogeneous: multiplying a positive input by a positive number does not multiply the output by the same number in general, since $\varphi(2z) = 2z/(1 + 2\lvert z \rvert)$ is not $2\varphi(z) = 2z/(1 + \lvert z \rvert)$. It is not a polynomial, since the absolute value in the denominator is not a polynomial, and it is not gated, since it does not multiply two projections of its input.
- The property `variant-of` is left out: the source lists the softsign among the activation functions but names no entry of this catalogue that it changes.