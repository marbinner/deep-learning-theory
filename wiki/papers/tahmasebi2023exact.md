---
type: paper
title: "The Exact Sample Complexity Gain from Invariances for Kernel Regression"
authors: ["Behrooz Tahmasebi", "Stefanie Jegelka"]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2303.14269"
summary: "Minimax-optimal kernel ridge regression rates for an invariant target on a compact manifold: a finite group multiplies the effective sample size by its order, and a positive-dimensional group also lowers the dimension."
review: draft
---

## What it shows

- Theorem 4.1: for kernel ridge regression on the Sobolev space of the quotient space $\mathcal{M}/G$ with an invariant target $f^\star$ in an invariant Sobolev space of smoothness $\vartheta s$, the excess risk is at most $32\bigl(\frac{1}{\kappa\vartheta}\frac{\omega_d}{(2\pi)^d}\frac{\sigma^2\,\mathrm{vol}(\mathcal{M}/G)}{n}\bigr)^{\vartheta s/(\vartheta s+d/2)}\lVert f^\star\rVert_{\mathcal{H}^{s\vartheta}_{\mathrm{inv}}}^{d/(\vartheta s+d/2)}$, where $d=\dim(\mathcal{M}/G)$ is the effective dimension and $G$ a compact Lie group acting smoothly on the compact boundaryless manifold $\mathcal{M}$ (the source reduces to isometric actions without loss of generality, replacing the metric by its average over the Haar measure of $G$).
- Setting $G$ to the trivial group recovers the non-invariant bound with $\dim(\mathcal{M})$ and $\mathrm{vol}(\mathcal{M})$, so the gain of the symmetry is twofold: the dimension in the exponent falls to that of the quotient, and the number of samples is multiplied by $\frac{\omega_{\dim(\mathcal{M})}/(2\pi)^{\dim(\mathcal{M})}}{\omega_d/(2\pi)^d}\cdot\frac{\mathrm{vol}(\mathcal{M})}{\mathrm{vol}(\mathcal{M}/G)}$, which is the group size $|G|$ for a finite group acting efficiently; intuitively, each sample conveys the information of $|G|$ data points.
- Theorem 4.3: a matching minimax lower bound for every estimator, with the same $n$, $\mathrm{vol}(\mathcal{M}/G)$ and $d$, so the rate of Theorem 4.1 and its prefactor in $d$ are optimal up to constants depending on $\kappa$.
- Theorem 4.4: the dimension counting theorem. The number $N(\lambda;G)$ of $G$-invariant Laplace–Beltrami eigenfunctions with eigenvalue at most $\lambda$ satisfies $N(\lambda;G)=\frac{\omega_d}{(2\pi)^d}\,\mathrm{vol}(\mathcal{M}/G)\,\lambda^{d/2}+O(\lambda^{(d-1)/2})$, the Weyl law of the quotient with the Neumann boundary condition that the fixed points of the action induce; this replaces the strategy of invariant polynomials of earlier work.
- Theorem 4.6 and Corollary 4.7: for finite-dimensional invariant RKHSs, the dimension of the space of low-energy functions and a rate showing the same gain of invariances as Theorem 4.1; the examples of Section 5 make it concrete: sets of $m$ elements and graphs on $m$ vertices gain a factor $m!$ (effectively $n\times m!$ samples), point clouds gain $n\times m!$ samples and a dimension reduction from $3m$ to $3m-6$, images gain $m^2$ from pixel shifts, sign flips of eigenvectors gain $2^m$, and BasisNet's change of basis reduces the dimension of the input space by $\dim(G)$.

> [!notation]
> - $\mathcal{M}$ — the input manifold of the results: a compact boundaryless Riemannian space.
> - $G$ — the group of transformations of the results: a compact Lie group acting smoothly on $\mathcal{M}$; the source assumes without loss of generality that the action is isometric for the averaged metric.
> - $\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})$ — the invariant Sobolev space: $G$-invariant functions on $\mathcal{M}$ with square-integrable derivatives up to order $s$.
> - $\vartheta$ — the smoothness exponent of the target relative to the kernel.
> - $\kappa$ — the constant that sets the kernel smoothness from the quotient dimension.
> - $\omega_d$ — the volume of the unit ball in $\mathbb{R}^d$.
> - $\mathrm{vol}$ — the volume of a set on the manifold.
> - $s$ — the smoothness of the invariant Sobolev space of the kernel.
> - $N(\lambda;G)$ — the number of $G$-invariant Laplace–Beltrami eigenfunctions with eigenvalue at most $\lambda$.

## Limits

- The target is exactly $G$-invariant and the hypothesis class contains only $G$-invariant functions; nothing is said about a target that only approximately has the symmetry.
- The bounds are for kernel ridge regression with an invariant kernel, in particular on an invariant Sobolev space, plus finite-dimensional invariant RKHSs; the paper does not bound a trained neural network. The examples of Section 5 read the settings of DeepSets, CNNs, point clouds, SignNet, BasisNet and GNNs off the kernel results.
- The inputs are assumed drawn uniformly from the manifold for simplicity (Section 3); the paper says its results hold for non-uniform cases too but states and proves the bound under the uniform assumption.
- The gain is asymptotic in $n$ with a fixed group and a fixed target regularity; the theorem does not say how large $n$ must be before the gain is visible at a given accuracy, and the rate keeps a curse of dimensionality in $d=\dim(\mathcal{M}/G)$.
- The prefactor $\kappa$ of the minimax bound is a constant of the construction, not an explicit function of the kernel.