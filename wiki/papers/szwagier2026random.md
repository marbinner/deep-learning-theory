---
type: paper
title: "A Random Matrix Analysis of Symmetric Tensor Unfolding"
authors: ["Tom Szwagier", "Xiaoyi Mai", "José Henrique de Morais Goulart"]
year: 2026
venue:
arxiv: "2611.05137"
doi:
summary: "A random matrix analysis of square unfolding under the symmetric spiked tensor model of even order: a sharp phase transition for partial recovery at the dimension to the power (k-2)/4, with its constant and the overlap."
review: draft
---

## What it shows

- **The spectrum of the unfolded noise** (Theorem 10, Corollary 11). Take the symmetric Gaussian noise tensor of the spiked tensor model of Montanari and Richard, of even order, and unfold it into a square matrix, with half of the axes as rows. Rescaled by a constant times the dimension to the power (order minus two) over four, its empirical spectral distribution converges almost surely to a mixture: a standard semicircle, with a weight of one over the factorial of half the order, and a point mass at zero with the rest. The proof projects the unfolding onto the symmetric tensors, which removes the repeated rows and columns, and shows that the result behaves like a Wigner matrix.
- **The phase transition** (Theorem 14). Add the planted rank-one tensor. The leading eigenvector of the square unfolding correlates with the lifted signal, the vectorized tensor power of the planted vector to half the order, exactly when the signal-to-noise ratio exceeds an explicit constant times the dimension to the power (order minus two) over four. Above that threshold the squared overlap tends to one minus the inverse square of the ratio. Below it, it tends to zero, and the leading eigenvalue sticks to the edge of the bulk. The authors present this as confirming the conjecture of Montanari and Richard (2014) on the scaling of unfolding for symmetric tensors.
- The same holds, with a threshold of the order of the dimension to the power order over four, for symmetric noise built from standard Gaussian entries without the factor $\sqrt{k/d}$ (Remark 15, Appendix B), and for several orthogonal spikes (Appendix C).

## Limits

- The proof covers even orders and the square unfolding only. For odd orders and for unfoldings that are not square, the paper conjectures thresholds of the same order with explicit constants, from the theory of disproportionate random matrices, and does not prove them (Section 4, Appendix E).
- What is proved is partial recovery of the lifted signal, not of the planted vector itself. A sharp transition from no recovery to exact recovery of the planted vector by recursive unfolding is conjectured (Appendix D).
- The paper is a preprint; its simulations are for order $4$ and dimensions up to $100$.
