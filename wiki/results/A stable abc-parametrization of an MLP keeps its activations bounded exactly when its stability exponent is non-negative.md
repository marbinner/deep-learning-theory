---
type: result
summary: An MLP in an abc-parametrization is stable exactly under the three groups of inequalities of the source's Theorem 3.3, one being non-negative r; among stable nontrivial ones it admits feature learning exactly when r is zero.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2021feature]]"
locator: "Theorems 3.3 and 3.6"
assumes: ["[[Wide hidden layers]]", "[[Stable abc-parametrization]]", "[[Tanh or smooth-relu nonlinearity]]"]
independent-of: [data, target]
shows: ["[[Feature learning (definition)]]"]
quantity: ["[[Stability exponent]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider an $L$-hidden-layer [[Multilayer perceptron]] of width $m$ in an abc-parametrization: each weight matrix is parametrized as $W^{(l)} = m^{-a^{(l)}} w^{(l)}$, each entry of the trainable parameter is initialized with variance $m^{-2\beta^{(l)}}$, and stochastic gradient descent with batch size 1 runs with learning rate $\eta m^{-c}$, where $\eta$ does not depend on $m$. Assume the [[Stable abc-parametrization]] condition: preactivations and activations have order-one coordinates at initialization and stay bounded throughout training as $m \to \infty$. Assume the nonlinearity is tanh or a smooth relu, the source's Assumption 3.1 ([[Tanh or smooth-relu nonlinearity]]). Then, with the [[Stability exponent]]

$$r = \min\bigl(a^{(L+1)} + \beta^{(L+1)},\; 2a^{(L+1)} + c\bigr) + c - 1 + \min_{1 \le l \le L}\bigl[2a^{(l)} + \mathbf{1}(l = 1)\bigr],$$

the parametrization is stable exactly under the inequalities of the source's Theorem 3.3, and among stable nontrivial parametrizations it admits feature learning — the change of the last-layer embedding $\Delta x_t^{(L)}$ has coordinates bounded below by a constant for some training routine and time — exactly when $r = 0$. The neural tangent parametrization has $r = 1/2$ and is in the kernel regime; the mean-field parametrization of one hidden layer has $r = 0$ and admits feature learning.

> [!notation]
> - $a^{(l)}$ — the power of $m$ by which the weight matrix of layer $l$ is divided in the parametrization.
> - $\beta^{(l)}$ — half the exponent of $m$ in the initialization variance of the trainable parameter of layer $l$: the source's $b_l$.
> - $c$ — the power of $m$ by which the learning rate is multiplied: the learning rate is $\eta m^{-c}$.
> - $r$ — the stability exponent of [[Stability exponent]].
> - $\Delta$ — the change of a quantity from its value at initialization.
> - $\xi$ — the input: the source writes it `\xi`, this wiki writes it $x$.

```quote
An abc-parametrization is stable iff all of the following are true (with intuitions in parentheses): [...] (pre)activations $x^{l}_{0},h^{l}_{0}$ at initialization are $\Theta(1)$ and logits $f_{0}$ are $O(1)$ [...] features don't blowup, i.e. $\Delta x_{t}^{l}=O(1)$ for all $l$ [...] logits don't blow up during training, i.e. $\Delta W_{t}^{L+1}x_{t}^{L},W_{0}^{L+1}\Delta x_{t}^{L}=O(1)$ [...] We say an abc-parametrization admits feature learning (resp. evolves the feature kernel) if, as $n\to\infty$, $\Delta x^{L}_{t}(\xi)$ has $\Omega(1)$ coordinates [...] for some training routine, time $t\geq 1$, and input $\xi$ [...] A nontrivial stable abc-parametrization admits feature learning iff it evolves the feature kernel iff $r=0$.
```

The quote splices the source's Theorem 3.3 (stability), its Definition 3.5 (feature learning) and its Theorem 3.6 (feature learning iff $r = 0$), in that order; the last sentence is Theorem 3.6's, not Theorem 3.3's.

## Proof

In the source, Section 3.2 and Appendix H: the exponent $r$ is computed from the scaling of the gradient of each layer under the Tensor Programs master theorem, and stability and feature learning are read off from the coordinate size of the updates.

## Remarks

- The source states stability as three groups of inequalities on the exponents (its Theorem 3.3) and feature learning as $r = 0$ for nontrivial stable parametrizations (its Theorem 3.6); the kernel regime is $r > 0$ (its Theorem 3.8). This note collects the exponent and the two ends of the dichotomy, not every inequality.
- The source writes the width as $n$ and the input as $\xi$, and the initialization exponent as $b_l$; this wiki writes the width $m$, the input $x$ and $\beta^{(l)}$ for the exponent, so the statement above uses $m$ and $\beta$ where the quote uses $n$ and $b$. The exponent $r$ is the source's own.
- Nontriviality — the function changes during training in the limit — is a further condition of the source's Theorem 3.4; without it a parametrization may have $r = 0$ and still not learn features.
- The source proves this for stochastic gradient descent with batch size 1 on multilayer perceptrons; the statement above says stochastic gradient descent with batch size 1, as the source does.