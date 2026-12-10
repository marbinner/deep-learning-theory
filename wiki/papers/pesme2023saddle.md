---
type: paper
title: "Saddle-to-Saddle Dynamics in Diagonal Linear Networks"
authors: [Scott Pesme, Nicolas Flammarion]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2304.00488"
doi: 10.52202/075280-0329
summary: Describes the whole trajectory of gradient flow over a two-layer diagonal linear network from a vanishing initialization as a sequence of jumps between sparse saddles, ending at the minimum l1-norm solution.
review: draft
---

## What it shows

- In the limit of a vanishing initialization, and after a rescaling of time by the logarithm of the inverse initialization scale, the prediction iterates of gradient flow over a two-layer diagonal linear network converge uniformly to a piecewise-constant process on every compact interval that contains none of its jump times (Theorem 2, Section 4). The process is defined by an algorithm that outputs the visited saddles and the jump times (Algorithm 1, Section 3.2).
- Every critical point of the non-convex training loss in the parameters that is not a global minimum is a saddle point, and its prediction vector is the minimizer of the loss over the coordinates outside its support (Proposition 1, Section 2.1). The saddles visited are therefore sparse vectors that fit the data partially.
- The limiting process is a mirror flow on the convex loss, with the hyperbolic entropy as potential, whose rescaled potential converges to the l1-norm (Section 2.2). The construction of the jumps is close to the LARS algorithm for the Lasso path, though each step depends on the whole trajectory (Section 3.2).
- Under a restricted isometry property of order twice the sparsity of the target, with a constant below the square root of two minus one, and a gap condition on the coordinates of a sparse target, the algorithm takes as many steps as the target has nonzero coordinates; step $k$ activates the $k$-th largest coordinate, up to an error proportional to the isometry constant, and the jump times are close to the reciprocals of the magnitudes of those coordinates (Proposition 2, Section 3.3).
- The analysis assumes only that the inputs are in general position, applies to both under- and overparametrized settings, and allows coordinates to deactivate as well as activate (Section 2.1 and Section 5).

## Limits

The result is for gradient flow, not gradient descent or stochastic gradient descent, and for the squared loss on a two-layer diagonal linear network whose initialization has every output weight at the same nonzero value and every input weight at zero, so that the prediction starts exactly at zero. It gives no rate of convergence in the initialization scale. The characterization of the visited saddles as a nested sequence of supports needs the restricted isometry property and a gap condition; without them the algorithm can activate and deactivate coordinates at the same step. The convergence is stated for the prediction vector, and the path followed between two jumps is recovered only through an arc-length reparametrization (Proposition 3).
