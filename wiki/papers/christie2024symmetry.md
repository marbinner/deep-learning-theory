---
type: paper
title: "Symmetry: a General Structure in Nonparametric Regression"
authors: ["Louis G. Christie", "John A. D. Aston"]
year: 2024
venue: "arXiv preprint"
arxiv: "2404.12943"
summary: "Nonparametric regression with partially symmetrised estimators and a two-step M-estimator of the maximal invariant subgroup, attaining the known-symmetry rate for compact Lebesgue spaces and Hölder targets."
review: draft
---

## What it shows

- Framework: regression $y_i = f(x_i) + \varepsilon_i$ on a space $\mathcal{X}$ with a locally compact Lie group $\mathcal{G}$ acting smoothly, properly and faithfully, and $f$ in a Hölder class $\mathcal{F}(M,\beta)$. For a closed subgroup $G$, a partially symmetrised estimator averages a base estimator $f_n$ over a discrete distribution on $G$ or over the Haar measure when $G$ is compact. Theorem 3.5 gives the integrated pointwise rate $n^{-2\beta/(2\beta+d-d^G)}$, where $\kappa_G$ is the dimension of a principal orbit of $G$; for compact $G$ with a $G$-invariant input distribution, Corollary 3.6 and Corollary 3.7 show the fully symmetrised estimator and its Monte Carlo version with $M \asymp n$ attain the same rate.
- Section 4 builds a Hausdorff metric on closed subgroups and a Lipschitz-action condition; Proposition 4.2 bounds the bias of a partially symmetrised estimator for an $G_0$-invariant target by the Hausdorff distance between $G$ and $G_0$ to the power $\min(\beta,1)$. The Error Minimising Symmetry $\hat{G}_\delta$ minimizes empirical error over a finite $\delta$-cover of closed connected subgroups stratified by orbit dimension, using an independent copy of the data.
- Theorem 4.5: on a compact $\mathcal{X}$, under the base-estimator conditions (E) and the geometry conditions (Q), the Best Symmetric Estimator the Best Symmetric Estimator symmetrized over the selected subgroup with a sample-dependent cover radius achieves the rate $n^{-2\beta/(2\beta+d-d^{G_{\max}(f,\mathcal{G})})}$, i.e. the rate of the known maximal invariant subgroup $G_{\max}(f^\star,\mathcal{G})$, up to a constant depending on the subgroup class. Theorem 4.7 gives the analogous local rate on a compact subset of a non-compact space.
- The paper illustrates the method on synthetic data: 3D rotations on the unit ball with a local constant estimator for $n \in \{30,50,75,100,150,200,300\}$ (Section 5.1), and translations on the 2-torus for $n$ up to larger samples (Section 5.2); in both cases the symmetrised estimator attains a faster rate when the target has symmetry, with a finite-sample penalty when no symmetry is present or the sample is small.

## Limits

- This is nonparametric regression with a base estimator satisfying locality and optimality conditions (E), such as a local constant or local polynomial estimator; it is not a neural network and gives no bound for gradient-trained networks.
- The adaptation theorems require the group action to be Lipschitz, the input measure conditions (Q) to hold, connected closed subgroups to suffice for the orbit dimension, and a finite $\delta$-cover of the subgroup space; the source says non-connected subgroups and local symmetries are left out (Section 6.1–6.2).
- Example 6.1 shows a negative result for uniformly estimating the exact maximal subgroup: there are sequences of functions with distinct maximal symmetries that are arbitrarily close in $L^2$ and in KL divergence, so no estimator achieves a vanishing uniform Hausdorff error; the positive result is for the estimation rate of $f$, not exact recovery of $G$.
- The method splits or reuses data for the two steps, which the paper says is wasteful with the split and hurts finite-sample performance when the target has no symmetry; the constants in the bounds are not explicit functions of the data distribution.

> [!notation]
> - $\varepsilon$ — the mean-zero label noise.
> - $M$ — the Hölder radius of the function class; the source writes it `L`.
> - $\beta$ — the Hölder smoothness exponent.
> - $\mathcal{G}$ — the ambient locally compact Lie group of transformations.
> - $G$ — a closed connected subgroup of $\mathcal{G}$.
> - $G_0$ — the target subgroup whose invariance the regression function has; the source writes it `H`.
> - $\kappa$ — the dimension of a principal orbit of a subgroup; $\kappa_G$ is its value for a subgroup $G$, written `d^G` in the source.
> - $\hat G_\delta$ — the error-minimizing subgroup selected from a finite $\delta$-cover.
> - $\delta$ — the radius of the finite cover of closed connected subgroups.
> - $\rho$ — a probability distribution on a subgroup.
