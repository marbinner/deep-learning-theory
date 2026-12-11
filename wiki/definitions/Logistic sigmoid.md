---
type: definition
kind: object
family: activation
aliases: [logistic function, sigmoid, sigmoid activation]
summary: The logistic function $1/(1+\mathrm{e}^{-z})$ used as the activation of a unit, smooth, increasing and bounded between zero and one.
axis: architecture
source: "[[sansone2017training]]"
locator: "Section III"
formula: "\\varphi(z) = \\frac{1}{1 + \\mathrm{e}^{-z}}"
smooth: yes
monotone: yes
bounded: yes
positively-homogeneous: no
polynomial: no
gated: no
review: draft
---

The **logistic sigmoid** is the activation

$$\varphi(z) = \frac{1}{1 + \mathrm{e}^{-z}},$$

where $z$ is the pre-activation of a unit, the affine function of its inputs that the activation acts on. It is smooth and strictly increasing on the whole line, and its values lie in the open interval $(0,1)$: it tends to $0$ as $z \to -\infty$ and to $1$ as $z \to +\infty$. Scaling the pre-activation by a positive factor does not scale the output by the same factor: at $z = 0$ a factor of two would ask for an output of $1$, where the function gives $1/2$. The function is not a polynomial; it is a function of one scalar and not a product of two projections of the input, so it is not a gated unit.

```quote
Let us recall the statistical properties of a single neuron characterized by an input vector $\mathbf{x}\in\mathbb{R}^{d}$, a weight vector $\mathbf{w}\in\mathbb{R}^{d}$, a bias $b\in\mathbb{R}$ and a standard logistic activation function $g(z)=1/(1+e^{-z})$.
```

> [!notation]
> - $z$ — the pre-activation of a unit: the real number to which the activation is applied.

## Remarks

- The source writes the activation as `g` and calls its argument the logit; this note writes the activation as $\varphi$, the wiki's symbol for an activation, and calls the argument the pre-activation. The quantity is the same.
- Its derivative is $\varphi'(z) = \varphi(z)\bigl(1 - \varphi(z)\bigr)$, which the source uses and bounds by $1/4$ in its analysis of vanishing gradients (Sections IV and V).
- The source reports the non-zero mean of the output and its low derivative at zero among the reasons commonly given for why deep networks with this activation are difficult to train (Section I).
- The source states that the output of a unit with this activation lies in $(0,1)$ and that its variance is at most $1/4$ (Sections III and V).