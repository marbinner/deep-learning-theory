---
type: definition
kind: object
aliases: [CP model, CP factorization model]
summary: A model whose output is a sum of rank-one tensors with trainable factors; for three modes it is a network with one hidden layer of units that multiply their inputs.
axis: architecture
source: "[[yarotsky2026vanishing]]"
locator: "Eq. (1), Section 2, and Section 4"
review: draft
---

A **canonical polyadic tensor model** with $m$ terms has as its output a tensor of order $\nu$ with sides of length $N$,

$$\hat A = \sum_{j=1}^{m} w_j^{(1)} \otimes w_j^{(2)} \otimes \dots \otimes w_j^{(\nu)} ,$$

and its parameters are the $\nu m$ factors $w_j^{(a)}$, vectors of length $N$ with real or complex entries. The number in parentheses names a mode here, and not a layer. The term $j$ is a rank-one tensor, and it plays the part of a hidden unit.

For $\nu = 3$ the model is a network with one hidden layer. Its input is a pair of symbols $(u, v)$, unit $j$ computes the product of the entries $w_j^{(1)}(u)$ and $w_j^{(2)}(v)$, and the output for the symbol $z$ is $\sum_j w_j^{(1)}(u)\, w_j^{(2)}(v)\, w_j^{(3)}(z)$.

```quote
We consider the task of fitting an order-$\nu$ tensor $T\in(\mathbb{K}^{p})^{\otimes\nu}$ by a CP model with $H$ terms (atoms): [...] CP model (1) can equivalently be viewed as a shallow network with $H$ multiplicative hidden units,
```

> [!notation]
> - $\hat A$ — the tensor that the model computes.
> - $\nu$ — the order of the tensor: the number of its modes.
> - $N$ — the length of each side of the tensor.
> - $a$ — the index of a mode, from $1$ to $\nu$.
> - $u$, $v$ — the two input symbols, for $\nu = 3$.
> - $z$ — an output symbol, for $\nu = 3$.

## Remarks

- For $\nu = 2$ the model is a product of two matrices, the model of [[Matrix factorization]].
- The source writes `H` for the number of terms, `p` for the side length and `\mathbf{u}_k^{(a)}` for the factors.
