---
type: result
summary: In a wide random fully connected network, the Fisher information matrix is block diagonal by unit up to terms that vanish with the width.
rigor: proved
kind: theorem
provenance: published
source: "[[amari2018fisher]]"
locator: "Theorem 1"
quantity: "[[Fisher information matrix]]"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Width tending to infinity at a fixed depth]]"]
independent-of: [data, algorithm, target]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the network be a fully connected feedforward network with the widths and the independent Gaussian weights and biases of [[Gaussian initialization of a fully connected network]], and whose output distribution is [[Gaussian likelihood with an inverse temperature]] with unit precision. Assume that all the widths are of order one common width (the paper's Domino Lemma, which holds whether a layer is wider or narrower than the one below it) and that the mean-field approximation of the paper applies, which replaces the sum over the units of a layer by its expectation (Equation (39) of the source). Then, in the limit of [[Width tending to infinity at a fixed depth]], the [[Fisher information matrix]] at the random parameters is block diagonal by unit: the blocks that couple two different units, in the same layer or in different layers, are of stochastic order one over the square root of the width.

```quote
We prove that, when the number $n$ of neural units in each layer is sufficiently large, the subblocks of the Fisher information matrix ${\bm{G}}$ corresponding to different layers are of order $1/\sqrt{n}$, which is negligibly small. Thus, ${\bm{G}}$ is approximated by a layer-wise diagonalized matrix. Furthermore, within the same layer, the subblocks among different units are also of order $1/\sqrt{n}$.

[...]

#### Theorem 1 .

The Fisher information matrix ${\bm{G}}$ is unit-wise diagonal except
for terms of stochastic order $O_{p}(1/\sqrt{n})$.
```

## Proof

In the source, Section 4. The proof evaluates the blocks of the Fisher between two units with the domino lemma, which shows that the product of the Jacobians of the layers above a unit is the identity up to a factor and an error of order one over the square root of the width (Equations (37)–(41)); the blocks that couple different units are then of that order, and the surviving blocks are the unit-wise ones.

## Remarks

- The source writes the width as `n` and the Fisher as `G`; this note writes the width as $m$ and the matrix as $F$, the wiki's symbol.
- The source remarks that the approximate block-diagonal structure is not closed under matrix multiplication or inversion: even if the off-block terms are of order one over the square root of the width, the off-block terms of the square and of the inverse are not, so the inverse of the approximation is not an approximation of the inverse (Section 4, Remark).
- The result is about the Fisher at the random parameters of the initialization. The source argues that the unit-wise Fisher gives an explicit natural gradient for a unit without a numerical inversion (Section 5), but it does not train a network to test the approximation.
