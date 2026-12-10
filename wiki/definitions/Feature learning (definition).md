---
type: definition
kind: property
summary: An abc-parametrization of a network admits feature learning when, in the infinite-width limit of training, the change of the last-layer embedding has coordinates bounded below by a constant for some training routine, time and input.
source: "[[yang2021feature]]"
locator: "Definition 3.5"
about: "[[Parametrizations and scaling limits]]"
review: draft
---

Consider a [[Multilayer perceptron]] of width $m$ in an abc-parametrization: each weight matrix is parametrized as $W^{(l)} = m^{-a^{(l)}} w^{(l)}$, each entry of the trainable parameter is initialized with variance $m^{-2\beta^{(l)}}$, and training runs with learning rate $\eta m^{-c}$, where $\eta$ does not depend on $m$. The parametrization **admits feature learning** if, as $m \to \infty$, the change of the last-layer embedding $\Delta x_t^{(L)}$ — the embedding of an input after $t$ steps of training minus its value at initialization — has coordinates of typical size bounded below by a constant ($\Omega(1)$ in the source's order notation) for some training routine, some time $t \ge 1$ and some input. The parametrization evolves the feature kernel if the normalized change of the inner products of the embeddings of two inputs, $\frac{1}{m}\bigl(x_t^{(L)\top} x_t^{(L)} - x_0^{(L)\top} x_0^{(L)}\bigr)$ taken coordinatewise, is $\Omega(1)$ in the same sense; the source proves the two conditions are equivalent, and hold exactly when $r = 0$, for a nontrivial stable abc-parametrization under its Assumption 3.1 on the nonlinearity ([[Tanh or smooth-relu nonlinearity]]).

> [!notation]
> - $a^{(l)}$ — the power of $m$ by which the weight matrix of layer $l$ is divided in the parametrization.
> - $\beta^{(l)}$ — half the exponent of $m$ in the initialization variance of the trainable parameter of layer $l$: the source's $b_l$.
> - $c$ — the power of $m$ by which the learning rate is multiplied: the learning rate is $\eta m^{-c}$.
> - $r$ — the stability exponent of [[Stability exponent]].
> - $\Delta$ — the change of a quantity from its value at initialization.
> - $\xi$ — the input: the source writes it `\xi`, this wiki writes it $x$.

```quote
We say an abc-parametrization admits feature learning (resp. evolves the feature kernel) if, as $n\to\infty$, $\Delta x^{L}_{t}(\xi)$ has $\Omega(1)$ coordinates (resp. $\frac{1}{n}(x^{L}_{t}(\xi)^{\top}x^{L}_{t}(\zeta)-x^{L}_{0}(\xi)^{\top}x^{L}_{0}(\zeta))=\Omega(1)$) for some training routine, time $t\geq 1$, and input $\xi$ (resp. $\xi,\zeta$).
```

## Remarks

- The source writes the width as `n` and the input as `\xi`; this wiki writes the width $m$ and the input $x$, so the statement above uses $m$ and $x$ where the quote uses `n` and `\xi`.
- Feature learning is a property of the parametrization in the infinite-width limit, not of a finite network: the source stresses that its statements are about the $n \to \infty$ limit and do not contradict the feature learning seen in finite-width standard-parametrization networks.
- The mean-field parametrization of one hidden layer and the maximal update parametrization at every depth admit feature learning; the neural tangent parametrization does not.
- This wiki writes $\beta^{(l)}$ for the initialization exponent where the source writes $b_l$, because $b^{(l)}$ is the bias vector of layer $l$ throughout the wiki.