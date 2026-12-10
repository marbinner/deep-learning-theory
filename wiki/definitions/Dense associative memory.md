---
type: definition
kind: object
axis: [architecture, algorithm]
summary: A binary associative memory whose energy sums a power of the overlap of the state with each stored pattern, so that sharper interactions pack more memories into the same number of units.
source: "[[krotov2016dense]]"
locator: "Section 2, Eq. (2)"
review: draft
---

A **dense associative memory** is a [[Hopfield network (definition)|Hopfield network]] whose energy is

$$E(s) = -\sum_{\mu=1}^{P} F\bigl(\xi_\mu^\top s\bigr)$$

for a smooth interaction function $F$, in place of the quadratic energy of the Hopfield network. The polynomial case is $F(u) = u^r$ for an integer $r$, and a rectified polynomial is $F(u) = u^r$ for $u \ge 0$ and $F(u) = 0$ for $u < 0$. The case $r = 2$ is the classical network; for $r > 2$ each term of the sum is sharper around its memory, so more memories can be packed into the same configuration space before their contributions interfere.

```quote
consider a modification of the standard energy [...] In this formula $F(x)$ is some smooth function (summation over index $i$ is assumed). The computational capabilities of the model will be illustrated for two cases. First, when $F(x)=x^{n}$ ($n$ is an integer number), which is referred to as a polynomial energy function. [...] In the case of the polynomial function with $n=2$ the network reduces to the standard model of associative memory [1].
```

> [!notation]
> - $F$ — the interaction function of a dense associative memory, applied to the overlap of a memory with the state.
> - $r$ — the interaction power: the exponent of the polynomial interaction function.
> - $u$ — the scalar argument of the interaction function.

## Remarks

- The source writes `n` for the interaction power; this note writes $r$, because $n$ is the number of training examples throughout the wiki.
- The source also studies the rectified polynomial, argues that its capacity is close to that of the polynomial for the same power, and uses it in its experiments. The definition above gives both.
- The definition fixes the memories, but the source learns them by backpropagation in its MNIST experiment ([[krotov2016dense]], Section 4). [[krotov2016dense]] also show that one step of its dynamics is dual to a feedforward network with one hidden layer whose activation is the derivative of the interaction function, which is how the model connects to deep learning.
