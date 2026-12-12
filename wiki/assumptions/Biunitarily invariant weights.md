---
type: assumption
summary: Every weight matrix is drawn from an ensemble whose density is invariant under left and right multiplication by orthogonal matrices, covering the i.i.d. Gaussian and the scaled orthogonal ensembles.
axis: initialization
source: "[[tarnowski2019dynamical]]"
locator: "Section III.1"
review: draft
---

Every weight matrix $W$ of the network is drawn from a biunitarily invariant ensemble: its density satisfies $P(UWV^{\top}) = P(W)$ for every pair of orthogonal matrices $U, V \in O(N)$, the density being invariant under left and right multiplication by orthogonal matrices. The source assumes this "to study two common weight initializations, Gaussian and scaled orthogonal, on the same footing"; in the large-width limit such matrices are $R$-diagonal in free probability, and a product of an $R$-diagonal operator with any operator remains $R$-diagonal.

> [!notation]
> - $P$ — the probability density of the weight matrix; the source writes it for the pdf of $W$.
> - $U$, $V$ — orthogonal matrices of the invariance: the density is unchanged under $W \mapsto UWV^{\top}$.
> - $N$ — the width of the weight matrix, the size of the square matrices the density lives on; the invariance holds for every $N$ the source considers.

```quote
To study two common weight initializations, Gaussian and scaled orthogonal, on the same footing, we assume that $W$ belongs to the class of biunitarily invariant random matrices, i.e. its pdf is invariant under multiplication by two orthogonal matrices, $P(\bm{UWV}^{T})=P(\bm{W})$ for $\bm{U},\bm{V}\in O(N)$. In the large $N$ limit these matrices are known in free probability as $R$-diagonal operators [24]. A product of $R$-diagonal operator with an arbitrary operator remains $R$-diagonal [25], thus the matrix $\bm{X}$ is $R$-diagonal too.
```

## Remarks

- This is the initialization condition [[tarnowski2019dynamical]] assumes for its universal large-depth formula for the singular value spectrum of the input-output Jacobian; the i.i.d. Gaussian ensemble and the scaled orthogonal ensemble both satisfy it, but an arbitrary i.i.d. ensemble need not.
- It is weaker than [[Independent Haar orthogonal weights]]: every Haar orthogonal matrix scaled by a constant is biunitarily invariant, but the Gaussian ensemble is not Haar orthogonal.
- Biunitary invariance is what makes the layer factors $R$-diagonal and gives the closed form of their generalized $R$-transform that the derivation of the limit spectrum rests on; the paper takes the $R$-diagonality from the free-probability literature (its reference [24]).