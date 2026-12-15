---
type: definition
kind: object
summary: "A fully connected network without biases whose activation is a single polynomial of degree r applied in every hidden layer."
axis: architecture
source: "[[shahverdi2026learning]]"
locator: "Section 3.2, Definition 2 and Eq. (3)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **polynomial MLP** of depth $L$ with widths $m_0 = d, \ldots, m_L = c$, weights $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ and activation polynomial

$$\varphi(z) = \sum_{i=0}^{r} a_i z^i, \qquad r > 1,$$

is the map

$$f(x;\theta) = W^{(L)} \circ \varphi \circ W^{(L-1)} \circ \cdots \circ \varphi \circ W^{(1)} x,$$

where $\varphi$ acts coordinatewise and there are no bias terms. The parameter vector is $\theta = (W^{(L)}, \ldots, W^{(1)})$, and the map is a vector-valued polynomial of degree at most $r^{L-1}$ in the input.

```quote
#### Definition 2 .

A Multi-Layer Perceptron (MLP) with architecture $\mathbf{d}=(d_{0},\ldots,d_{L})$, activation function $\sigma$ and weights $\mathbf{W}=(W_{1},\ldots,W_{L})$ is the map $f_{\mathbf{W}}\colon\mathbb{R}^{d_{0}}\rightarrow\mathbb{R}^{d_{L}}$ given by the composition:

$$f_{\mathbf{W}}=W_{L}\circ\sigma\circ\cdots\circ\sigma\circ W_{1},$$

(1)

where $\sigma$ is applied coordinate-wise.

[...]

As anticipated, from now on, we assume that $\sigma$ is a (univariate) polynomial of some degree $r>1$:

$$\sigma(x)=\sum_{i=0}^{r}a_{i}x^{i}.$$

(3)
```

> [!notation]
> - $r$ — the degree of the activation polynomial.
> - $a_i$ — the coefficient of $z^i$ in the activation polynomial.
> - $c$ — the output dimension $m_L$.
> - $z$ — a scalar input to the activation polynomial.

## Remarks

- The source writes the activation as `\sigma` and the widths as `d_i`; this wiki writes the activation as $\varphi$, since $\sigma$ denotes a standard deviation, and uses the widths $m_l$ with $m_0 = d$ and $m_L = c$.
- The monomial network of [[Deep polynomial network (definition)]] is the special case $a_r = 1$ and all other coefficients zero.
- For fixed $\varphi$, the set of functions computed is the neuromanifold of the architecture; the paper studies its Zariski closure, which is an algebraic variety in the finite-dimensional space of polynomial maps of degree at most $r^{L-1}$ (Section 3.2).
