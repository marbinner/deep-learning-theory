---
type: paper
title: "A Bifurcation Theory for the Equilibria of Modern Hopfield Networks"
authors: ["Vincenzo Maria Schimmenti", "Matteo Ciarchi"]
year: 2026
venue: arXiv preprint
arxiv: "2609.07757"
summary: "Stability and bifurcation criteria for the fixed points of modern Hopfield networks with general pattern statistics, applied to random, block-correlated and hierarchical pattern ensembles."
review: draft
---

> [!notation]
> - $N_{\mathrm{dim}}$ — the number of stored patterns of the modern Hopfield network in the source's Section II; the source writes `K`.
> - $M$ — the number of blocks of stored patterns in the source's Section II; the source writes `M`.
> - $d_{\mathrm{feat}}$ — the dimension of the feature space of the patterns in the source's Section II; the source writes `N`.
> - $\alpha$ — the number of patterns in each block in the source's Section II: $N_{\mathrm{dim}} = \alpha M$; the source writes `alpha`.
> - $\rho_{0}$ — the inter-block correlation in the source's Section II; the source writes `rho_{0}`.
> - $\rho_{1}$ — the intra-block correlation in the source's Section II; the source writes `rho_{1}`.
> - $\beta$ — the inverse temperature of the softmax of the source's dynamics; the source writes `beta`.
> - $c$ — a constant of the source's bounds; the source writes `c`.

## What it shows

- The fixed points of a modern Hopfield network with an arbitrary set of stored patterns are the maxima of a convex-dual functional on the pattern simplex, whose quadratic term is the Gram matrix of the patterns and whose entropy term is controlled by the inverse temperature; the stability of a fixed point is decided by the largest eigenvalue of the Gram matrix projected onto the local tangent space of the simplex (Section I, Eqs. (4)–(10)).
- For the source's i.i.d. Gaussian patterns, the first instability of the uniform fixed point occurs at a critical inverse temperature given by Eq. (14) of the source, by the Marchenko–Pastur edge, and the fixed-point structure shows a single transition from the uniform state to states localized on single patterns (Section II).
- For the source's block ensemble of $\alpha M$ patterns with intra-block correlation $\rho_{1}$ and inter-block correlation $\rho_{0}$, the uniform state first bifurcates to fixed points concentrated inside single blocks, and a second bifurcation localizes them on single patterns; for specific values of the block size and of $\alpha$ the second temperature is lower than the first, and the transition becomes unique. The criterion on the first bifurcation reproduces the observed first transition (Section II).
- In the continuum limit of a hierarchical Gram matrix, the layer selected at inverse temperature $\beta$ maximizes a layer free energy; the hierarchy of bifurcations is continuous when the level energy is concave in the entropy of a block and discontinuous — a Maxwell construction — when it is not (Section II, Eqs. (15)–(16)).
- On MNIST images compressed to a latent space, the first fixed point is a mixture of different digits and increasing $\beta$ generates more defined mixtures, which correspond to averages of correlated patterns; the estimated instability of the uniform fixed point matches the observed initial dip in entropy quantitatively. The source notes, however, that the bifurcation sequence seems to concentrate the fixed points on single patterns immediately, with the entropy decreasing smoothly, because the MNIST Gram matrix resembles an i.i.d. matrix (Section III); on a hematopoiesis dataset the cascade of fixed-point splittings follows the correlated groups of cell identities (Section IV), and hierarchical clustering of the stored patterns reproduces the hierarchy of bifurcations (Section V).

## Limits

- The analysis is of the equilibria of the deterministic dynamics and of the fixed points of the convex-dual functional; the paper lists annealing dynamics in $\beta$, finite-temperature sampling and basins of attraction as future work (Section VI).
- The two-transition picture for block-correlated patterns is derived by symmetry of the idealized block ensemble and verified numerically for random block Gram matrices; no theorem gives the number of patterns per block at which individual patterns become reliably retrievable, and the paper states that the criterion on the first bifurcation "reproduces well the first transition", not that it locates the second exactly (Section II).
- The statements about MNIST and hematopoiesis are numerical observations of fixed points, not theorems about retrieval reliability (Sections III–V).