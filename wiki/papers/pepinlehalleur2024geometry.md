---
type: paper
title: "Geometry of fibers of the multiplication map of deep linear neural networks"
authors: [Simon Pepin Lehalleur, Richárd Rimányi]
year: 2024
venue: arXiv preprint
arxiv: "2411.19920"
summary: Determines the codimension and number of top-dimensional components of the fiber of the matrix product map of a deep linear network, and shows the real log canonical threshold is half the codimension.
review: draft
---

## What it shows

- Treats the space of tuples of composable matrices with prescribed layer dimensions as a representation of an equioriented type-A quiver, and determines the codimension and the number of top-dimensional irreducible components of the variety where the product has a prescribed rank or is a prescribed matrix (Theorems 5.5, 6.1 and 7.10).
- Shows that the codimension and the component count are invariant under arbitrary permutations of the layer dimension vector, although the variety and its dimension are not (Corollary 5.10, Remark 5.11).
- Gives an explicit formula for the codimension of the fiber $\operatorname{mult}^{-1}(B)$ of the matrix product map over a matrix $B$ of rank $r$, in terms of the ordered layer widths and $r$, and specializes it to equal layer widths $d$ and target zero, where the codimension grows as $\frac{(L+1)}{L}\frac{d^2}{2}$ for fixed depth $L$ and large $d$ (Theorem 7.10, Example 7.12).
- For the squared Frobenius distance from the product of a weight tuple to $B$, proves that the real log canonical threshold equals half the codimension of the fiber of the product map over $B$ (Theorem 8.6), matching Aoyagi's calculation.
- States the same formula for the real log canonical multiplicity in terms of the layer widths (Theorem 8.6, Remark 8.7).

> [!notation]
> - $\operatorname{mult}$ — the map from a tuple of matrices to their product.
> - $r$ — the rank of the target matrix $B$.

## Limits

The results are for fixed finite layer dimensions and a fixed realizable linear target. The threshold proved is the global real log canonical threshold; the authors state that they expect the analogous local formula at every optimal parameter and leave it for future work (Remark 8.7). The paper does not take a sample-size limit or consider widths that grow with the sample size.
