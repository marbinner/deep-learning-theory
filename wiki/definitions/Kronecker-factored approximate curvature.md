---
type: definition
kind: procedure
summary: A natural-gradient method that replaces the Fisher by a block matrix of Kronecker products, one block for each pair of layers, whose inverse is approximated as block-diagonal or block-tridiagonal.
axis: algorithm
source: "[[martens2015optimizing]]"
locator: "Section 3, Equation (1)"
review: draft
---

**Kronecker-factored approximate curvature** (K-FAC) is a [[Natural gradient descent|natural-gradient]] method for a feedforward network that replaces the [[Fisher information matrix]] by a block matrix, with one block for each pair of layers. Each block is approximated by the Kronecker product of two smaller matrices: the cross second moment of the inputs to the two layers and the cross second moment of the back-propagated derivatives at the two layers; for a diagonal block these are the second moment of that layer's inputs and the second moment of its derivatives. The inverse of that block matrix is then approximated as block-diagonal or block-tridiagonal, so that the natural-gradient step can be computed without forming or inverting the full Fisher.

```quote
We propose an efficient method for approximating natural gradient descent in neural networks which we call Kronecker-factored Approximate Curvature (K-FAC). K-FAC is based on an efficiently invertible approximation of a neural network’s Fisher information matrix which is neither diagonal nor low-rank, and in some cases is completely non-sparse. It is derived by approximating various large blocks of the Fisher (corresponding to entire layers) as being the Kronecker product of two much smaller matrices.
```

## Remarks

- The source writes the Fisher as `F`, the layer index as `i` and `j`, the second moment of the inputs as `\bar{A}` and the second moment of the derivatives as `G`; the definition above states the approximation in words and does not reuse those letters.
- The Kronecker factorization is an approximation: the expectation of a Kronecker product is not, in general, the Kronecker product of the expectations, and the source says it is unlikely to become exact under any realistic set of assumptions.
- The source further assumes that the inverse of the block matrix is block-diagonal or block-tridiagonal, and reports that this structure holds approximately for the inverse Fisher but not for the Fisher itself.
- K-FAC is a [[Preconditioned stochastic gradient descent|preconditioned stochastic gradient]] method; its preconditioner is the approximate inverse Fisher rather than a scalar learning rate.