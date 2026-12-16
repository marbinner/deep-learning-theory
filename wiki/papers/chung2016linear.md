---
type: paper
title: "Linear readout of object manifolds"
authors: [SueYeon Chung, Daniel D. Lee, Haim Sompolinsky]
year: 2016
venue: "Physical Review E 93, 060301(R)"
arxiv: "1512.01834"
doi: 10.1103/PhysRevE.93.060301
summary: "A replica calculation of the capacity of a perceptron to classify object manifolds — compact sets of neural responses to variants of one object — as a function of the manifolds' dimension, size and shape."
review: draft
---

Let $N$ be the number of neurons, $P$ the number of [[Object manifold|object manifolds]] in $\mathbb{R}^{N}$, $D$ the affine dimension of a manifold, $\rho$ its radius relative to the distance between the centers, $\kappa$ the margin of the readout and $\alpha = P/N$ the load; the manifold capacity $\alpha_{\mathrm{M}}$ is the largest load at which a [[Perceptron readout of object manifolds]] separates the manifolds with margin $\kappa$.

> [!notation]
> - $N$ — the dimension of the neural state space: the number of neurons whose responses are read out.
> - $P$ — the number of manifolds in the ensemble.
> - $D$ — the affine dimension of one manifold.
> - $\rho$ — the radius of a manifold, its extent relative to the distance between the centers; the source writes it `R`.
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.
> - $\alpha$ — the load: the number of manifolds per neural dimension, $\alpha = P/N$. The wiki writes the load of a point-classification problem with a different letter ([[Critical storage capacity]]); the source writes the load `\alpha` there too.
> - $\alpha_{\mathrm{M}}$ — the manifold capacity: the largest number of separable manifolds per neural dimension at margin $\kappa$.

## What it shows

- A statistical-mechanical theory of the linear separability of continuous manifolds by a perceptron, extending Gardner's calculation for isolated points (Section "Replica theory"): the capacity of $P$ line segments in $\mathbb{R}^N$ of relative extent $\rho$, with the explicit zero-margin expression $\alpha_1^{-1}(0,\rho) = \frac{1}{2} + \frac{2}{\pi}\arctan \rho$ (Eq. (3) and the paragraph after it).
- The capacity of $D$-dimensional balls of radius $\rho$ with random centers and random orthonormal directions, as a function of the margin and the three regimes of the solution — interior, touching and fully embedded manifolds (Section "$D$-dimensional balls", Eqs. (4) and (5)).
- The high-dimensional limits: for $D \gg 1$ and $\rho \propto D^{-1/2}$ the capacity of the balls equals that of points at an effective margin $\kappa + \rho\sqrt{D}$; for larger $\rho$ it vanishes as $(1 + \rho^{-2})/D$ (Section "$D$-dimensional balls").
- The effect of the shape of the convex hull: smooth $L_p$ balls with $1 < p < \infty$ behave like the $L_2$ ball, while faceted $L_p$ balls with $p \le 1$ add support configurations in which a flat side lies in the margin (Section "$L_p$ balls", with the $D = 2$ case solved in the supplementary material).

## Limits

- The analysis is a replica-symmetric calculation in the thermodynamic limit $N, P \to \infty$ with the load $P/N$ and the manifold geometry fixed; the derivations are given in the paper's supplementary material, not in the five pages of the paper itself.
- The manifolds are idealized: compact convex sets in affine subspaces with random Gaussian centers and randomly oriented orthonormal basis vectors, and random binary labels (Sections "Line segments" and "$D$-dimensional balls").
- Generalization from a finite sample of points on the manifolds is not addressed: the theory is about the separability of fully observed manifolds (Section "Discussion").