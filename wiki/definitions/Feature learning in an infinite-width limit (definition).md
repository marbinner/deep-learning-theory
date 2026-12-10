---
type: definition
kind: property
summary: The property of a parametrization that, as the width grows, the activation of the last hidden layer changes by an amount that does not vanish for some training run, time and input.
source: "[[yang2021feature]]"
locator: "Definition 3.5"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

An abc-parametrization **admits feature learning** in the infinite-width limit if, as the width $m$ grows, the change of the activation $z^{(L-1)}$ of the last hidden layer has coordinates of size $\Omega(1)$ for some training routine, some time $t \ge 1$ and some input $x$: that is, if

$$\Delta z^{(L-1)}_t(x) = z^{(L-1)}_t(x) - z^{(L-1)}_0(x)$$

has coordinates of size $\Omega(1)$ as $m \to \infty$, in the sense that $\sqrt{\lVert \Delta z^{(L-1)}_t(x) \rVert^2 / m}$ is bounded below by a positive constant with high probability for large $m$. A training routine is a learning rate, a sequence of input and label pairs, and a loss that is continuously differentiable in the prediction of the network.

```quote
Definition 3.5 (c.f. Definitions H.9 and H.11 ) . We say an abc-parametrization admits feature learning (resp. evolves the feature kernel) if, as $n\to\infty$, $\Delta x^{L}_{t}(\xi)$ has $\Omega(1)$ coordinates (resp. $\frac{1}{n}(x^{L}_{t}(\xi)^{\top}x^{L}_{t}(\zeta)-x^{L}_{0}(\xi)^{\top}x^{L}_{0}(\zeta))=\Omega(1)$) for some training routine, time $t\geq 1$, and input $\xi$ (resp. $\xi,\zeta$).
```

> [!notation]
> - $z^{(l)}_t$ — the activation of layer $l$ after $t$ steps of training; $z^{(l)}_0$ is its value at initialization.
> - $\Delta$ — a change of the activation over $t$ steps of training, as in $\Delta z^{(l)}_t$.
> - $F_t$ — the feature kernel after $t$ steps: $F_t(x, x') = z^{(L-1)}_t(x)^\top z^{(L-1)}_t(x')/m$.

## Remarks

- The source defines feature learning on the last hidden layer of its $L$-hidden-layer network, which is layer $L$ there; this note calls that layer $L-1$, because the wiki's $L$ counts the output layer.
- The source gives a second definition, that the parametrization evolves the feature kernel, and proves that a nontrivial stable parametrization admits feature learning exactly when it evolves the feature kernel (Theorem 3.6). The feature kernel of an input pair is $F_t(x, x') = z^{(L-1)}_t(x)^\top z^{(L-1)}_t(x')/m$.
- The source notes that feature learning in layer $l$ implies it in every layer above it (Theorem H.13).
