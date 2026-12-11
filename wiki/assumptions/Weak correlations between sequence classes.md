---
type: assumption
summary: The normalized vectors of the conditional distributions of the sequence classes are almost orthonormal, and the vocabulary is much larger than the square of the number of classes.
axis: data
source: "[[tian2023scan]]"
locator: "Assumption 2"
review: draft
---

The number of tokens $M$ is much larger than the square of the number of classes $J$. For each class, let $\varrho$ be its vector of conditional probabilities over the context tokens, normalized to unit length. The Gram matrix of these vectors is $I+E$: the eigenvalue of $E$ with the largest absolute value is below $1/J$ in absolute value, and every eigenvalue of $E$ is at least $6/\sqrt{M}$ in absolute value. The source calls this the case of weak correlations between the classes.

```quote
We assume $M\gg K^{2}$ and
$\{{\bm{f}}_{n}\}_{n=1}^{K}$ satisfies $F^{\top}F=I+E$, where the eigenvalues of
$E\in\mathbb{R}^{K\times K}$ satisfies $|\lambda_{1}|<\frac{1}{K}$ and $|\lambda_{i}(E)|\geq\frac{6}{\sqrt{M}},\forall i\in[K]$.
```

> [!notation]
> - $M$ — the number of tokens in the vocabulary.
> - $J$ — the number of sequence classes; the source writes it `K`.
> - $\varrho$ — the vector of conditional probabilities of a class over the context tokens, normalized to unit length; the source writes it `f_n`.
> - $E$ — the Gram matrix of the vectors $\varrho$, less the identity.

## Remarks

- The source's condition is on the vectors of conditional probabilities of the classes, not on the sequences themselves.
- The two bounds are consistent because $M\gg J^2$ makes $6/\sqrt{M}$ smaller than $1/J$.
- The assumption is used in the proof of the dynamics of the decoder layer, whose coefficients enter the dynamics of the attention logits.