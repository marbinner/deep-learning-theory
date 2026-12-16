---
type: paper
title: "Classification and Geometry of General Perceptual Manifolds"
authors: [SueYeon Chung, Daniel D. Lee, Haim Sompolinsky]
year: 2018
venue: "Physical Review X 8, 031003"
arxiv: "1710.06487"
doi: 10.1103/PhysRevX.8.031003
summary: "A replica theory of the linear separation of perceptual manifolds of arbitrary geometry, with anchor-point measures of manifold radius and dimension that determine the classification capacity, and the effect of label sparsity."
review: draft
---

Let $N$ be the dimension of the neural state space, $P$ the number of [[Object manifold|object manifolds]], $D$ the affine dimension of a manifold, $\kappa$ the margin of the readout and $\alpha_{\mathrm{M}}$ the [[Manifold capacity (definition)|manifold capacity]]: the largest load $\alpha = P/N$ at which a [[Perceptron readout of object manifolds]] separates the manifolds with margin $\kappa$. $R_{\mathrm{M}}$ and $D_{\mathrm{M}}$ are the manifold anchor radius and dimension, and $R_{\mathrm{g}}$ and $D_{\mathrm{g}}$ the Gaussian radius and Gaussian dimension of the manifold shape.

> [!notation]
> - $N$ — the dimension of the neural state space.
> - $P$ — the number of manifolds in the ensemble.
> - $D$ — the affine dimension of one manifold.
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.
> - $\alpha$ — the load: the number of manifolds per neural dimension, $\alpha = P/N$. The wiki writes the load of a point-classification problem with a different letter ([[Critical storage capacity]]); the source writes the load `\alpha` there too.
> - $\alpha_{\mathrm{M}}$ — the manifold capacity: the largest number of separable manifolds per neural dimension at margin $\kappa$.
> - $R_{\mathrm{M}}$, $D_{\mathrm{M}}$ — the manifold anchor radius and the manifold anchor dimension, the statistics of the anchor points of the maximum-margin solution; see [[Manifold anchor radius (definition)]] and [[Manifold anchor dimension (definition)]].
> - $R_{\mathrm{g}}$, $D_{\mathrm{g}}$ — the Gaussian radius and the Gaussian dimension of the manifold shape, the anchor statistics for small manifolds; see [[Manifold Gaussian radius (definition)]] and [[Manifold Gaussian dimension (definition)]].

## What it shows

- A replica calculation of the maximal load $\alpha_{\mathrm{M}}(\kappa)$ at which a hyperplane separates $P$ randomly labelled $D$-dimensional manifolds in $\mathbb{R}^N$ with margin $\kappa$, for arbitrary compact manifold geometry, as self-consistent KKT conditions on the manifold anchor point (Sections II, III and IV.1, Eqs. (7), (8), (11) and (20)), with bounds $\alpha_0^{-1}(\kappa) \le \alpha_{\mathrm{M}}^{-1}(\kappa) \le \alpha_0^{-1}(\kappa) + D$ from the limits of point-like and subspace-like manifolds (Eq. (8)).
- The anchor radius $R_{\mathrm{M}}$ and anchor dimension $D_{\mathrm{M}}$, geometric measures read off the statistics of the anchor points, and the finding that the capacity of high-dimensional manifolds is approximated by that of $\ell_2$ balls with those radius and dimension (Section IV, Eqs. (28), (29) and (32)).
- The three regimes of manifold size: for small manifolds the capacity tends to that of points, for large manifolds to $1/D$, with a smooth cross-over at $R_{\mathrm{g}} \propto 1/\sqrt{D_{\mathrm{g}}}$ worked out on $\ell_2$ ellipsoids, $\ell_1$ balls and ring manifolds (Sections IV and V).
- The effect of imbalanced (sparse) labels: sparsity raises the capacity only when the scaled sparsity — the fraction of positively labelled manifolds times $1 + R_{\mathrm{g}}^2$ — is below about one, and then through a universal function of that quantity and $D_{\mathrm{g}}$ (Section VI, Eqs. (53) to (57)).
- An application to real data: the SVD spectrum of the readout-layer representations of one ImageNet class in a GoogLeNet, with the Gaussian dimension of the fitted ellipsoid of order fifteen against a nominal dimension of $1023$ (Section V.1, Fig. 8), and agreement of the theory with numerical maximum-margin simulations throughout (Sections V and VI).

## Limits

- The calculation is a replica-symmetric statistical-mechanical one in the thermodynamic limit $N, P \to \infty$ with the load and the manifold geometry fixed; the manifold basis vectors and centers are i.i.d. Gaussian and the labels are random and balanced unless Section VI says otherwise (Section III).
- Correlations between the affine subspaces of different manifolds are excluded; the paper lists them, together with generalization from finite samples and unrealizable classification, as extensions left to future work (Section VII).
- The theory is about linear separability of fully observed manifolds, not about training a classifier on samples (Section VII).