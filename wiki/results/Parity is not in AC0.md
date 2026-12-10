---
type: result
summary: The parity function on N bits, which is one exactly when the number of ones is odd, is not computed by any constant-depth polynomial-size family of unbounded fan-in AND and OR circuits.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2022saturated]]"
locator: "Section 4"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Circuit complexity]]"]
review: draft
---

Let $\bigoplus$ be the parity function: for every $N$, $\bigoplus(x_1,\dots,x_N)$ is $1$ exactly when an odd number of the bits $x_1,\dots,x_N$ are $1$. Then $\bigoplus$ is not in $\mathsf{AC}^{0}$ ([[AC0]]): no family of [[Boolean circuit|Boolean circuits]] of constant depth and polynomial size, with unbounded fan-in AND and OR gates, computes $\bigoplus$ on inputs of every length. The result is about circuits and says nothing about any model of learning.

```quote
Whereas parity and other basic regular languages are outside $\mathsf{AC}^{0}$ (Furst et al., 1981), $\mathsf{TC}^{0}$ properly contains parity, although it is unknown whether it contains all the regular languages.
```

## Proof

The source states the result without proof and attributes it to Furst, Saxe and Sipser (1981); this note does not reproduce their proof ([[merrill2022saturated]], Section 4).

## Remarks

The statement is non-uniform, as the class is: it rules out every constant-depth family of polynomial size, whether or not the family is computable. The source writes the input length as `n`; this note writes it as $N$, because $n$ is the wiki's number of training examples. The result separates $\mathsf{AC}^{0}$ from the class [[TC0]] only together with the fact that parity is in [[TC0]]; it says by itself only that parity is outside $\mathsf{AC}^{0}$.
