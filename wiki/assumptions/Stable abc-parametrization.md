---
type: assumption
summary: The preactivations and activations have coordinates of order one at initialization and stay bounded throughout training, as the width grows.
axis: initialization
source: "[[yang2021feature]]"
locator: "Section 3.2, Definition H.4"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

An [[abc-parametrization (definition)|abc-parametrization]] is **stable** if, as the width $m$ grows, the preactivations $h^{(l)}$ and activations $z^{(l)}$ of every layer have coordinates of order one at initialization, and their coordinates and the logit $f$ stay $O(1)$ throughout the course of stochastic gradient descent.

```quote
We will only consider abc-parametrizations such that, as $n\to\infty$, 1) the preactivations $\{h^{l}\}_{l}$ and activations $\{x^{l}\}_{l}$ have $\Theta(1)$ coordinates at initialization, and 2) their coordinates and the logit $f(\xi)$ all stay $O(1)$ throughout the course of SGD. [...] We call any such parametrization stable
```

> [!notation]
> - $h^{(l)}$ — the preactivation of layer $l$: the input to the activation of that layer.
> - $z^{(l)}_t$ — the activation of layer $l$ after $t$ steps of training; $z^{(l)}_0$ is its value at initialization.

## Remarks

- The coordinates may depend on the training time and on the learning rate; in particular they may diverge with time. What the condition excludes is a dependence on the width that makes them leave the floating-point range (Section 3.2).
- The source defines the condition formally in Definition H.4; the passage quoted is the informal statement in the main text.
- The paper writes the activation as `x^l` and the width as `n`; this note writes $z^{(l)}$ and $m$, as the notation of the whole wiki does.
- Stable parametrizations are characterized by three inequalities on the exponents, so that they form a polyhedron (Theorem 3.3).
