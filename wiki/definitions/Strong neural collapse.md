---
type: definition
kind: property
summary: An explicit algebraic state of the free last-layer features, classifier and bias, stronger than neural collapse.
source: "[[mixon2022neural]]"
locator: "Section 2, (SNC1)–(SNC3)"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]"]
uses: ["[[Simplex equiangular tight frame]]"]
review: draft
---

A state of the [[Unconstrained last-layer features|unconstrained last-layer features]] with [[Balanced class sizes|balanced classes]] exhibits **strong neural collapse** if the classifier $W^{(L)}$, the bias $b^{(L)}$ and the matrix $\Phi$ of features satisfy

$$W^{(L)}W^{(L)\top} = \sqrt{N}\left(I_C - \frac{1}{C}\mathbf{1}_C\mathbf{1}_C^\top\right), \qquad \Phi = \frac{1}{\sqrt{N}}\left(W^{(L)} \otimes \mathbf{1}_N\right)^\top, \qquad b^{(L)} = \frac{1}{C}\mathbf{1}_C .$$

```quote
[...] the following phenomena emerges from this local optimization, which we collectively refer to as strong neural collapse:

$\displaystyle WW^{\top}$
$\displaystyle=\sqrt{N}(I_{C}-\frac{1}{C}1_{C}1_{C}^{\top}),$

(SNC1)

$\displaystyle H$
$\displaystyle=\frac{1}{\sqrt{N}}(W\otimes 1_{N})^{\top},$

(SNC2)

$\displaystyle b$
$\displaystyle=\frac{1}{C}1_{C}.$

(SNC3)
```

> [!notation]
> - $\Phi$ — the matrix whose columns are the last-layer features of the training examples, in $\mathbb{R}^{m \times CN}$.

## Remarks

The three conditions are numbered (SNC1)–(SNC3) in the source. The first says that the classifier's rows have equal norm and equal pairwise inner product, the second that every feature of a class equals the corresponding classifier row up to a common scale, and the third that the bias is constant. [[mixon2022neural]] prove that every state of strong neural collapse has zero empirical risk and satisfies the four properties of [[The four properties of neural collapse|neural collapse]].
