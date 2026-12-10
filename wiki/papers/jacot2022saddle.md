---
type: paper
title: "Saddle-to-Saddle Dynamics in Deep Linear Networks: Small Initialization Training, Symmetry, and Sparsity"
authors: [Arthur Jacot, François Ged, Berfin Şimşek, Clément Hongler, Franck Gabriel]
year: 2022
venue: arXiv preprint
arxiv: "2106.15933"
summary: Shows that the initialization scale decides whether a deep linear network starts near a minimum or near a saddle, proves the first escape from the origin, and conjectures a sequence of saddles of increasing rank.
review: draft
---

## What it shows

- For deep linear networks of width $w$ whose parameters are independent Gaussian with a variance that scales as a negative power of the width, the distance from the initialization to the nearest global minimum and to the nearest saddle has a different order in the three regimes of that exponent: below one, at one, and above one (Theorem 1, Section 3). Below one the initialization is close to a global minimum and far from any saddle; above one it is close to a saddle and far from any global minimum.
- Fixing the width and taking the scale of a Gaussian initialization to zero, gradient flow leaves the saddle at the origin along a path that is, up to a rotation of the hidden layers, the inclusion of a width-one path, provided the largest singular value of the gradient of the cost at the origin is simple (Theorem 2, Section 5.1). The limit holds with probability one for depth at most three and with probability at least one half beyond.
- The escape time grows as the initialization shrinks: as the logarithm of the inverse scale for depth two, and as a negative power of the scale that depends on the depth beyond, so a deeper network escapes more slowly (Section 5.1).
- The paper conjectures that the whole trajectory is a concatenation of paths from saddle to saddle, each saddle the inclusion of a local minimum of a network of the width it has reached, until a global minimum or a point at infinity (Conjecture 3, Section 5.2). Each visited saddle and path is balanced (Remark 4).
- The conjecture amounts to a greedy low-rank algorithm that fits a width-one network, then a width-two network, and so on, and the paper uses a version of that algorithm to approximate the visited saddles and paths in its experiments (Section 5.3).
- A description of the paths that escape a saddle relates them to the paths of the Taylor approximation of the loss of the order of the depth, in the spirit of the Hartman-Grobman theorem (Theorem 5, Section 5.4).

## Limits

Only the first jump is proved. The conjecture for the later jumps is supported by numerical experiments on a matrix completion task, not by a proof, and the paper says what a proof would need: that the flow approaches each later saddle along a direction that is not bad, and an analysis of the local structure of a rank-one saddle, whose Hessian is not null (Remark 6). The theorem on the first path is asymptotic in the initialization scale and gives no rate. The paper's experiments use gradient descent with a small step, while the theory is about gradient flow. The cost is a general differentiable convex function of the matrix computed by the network, so the statements are not specific to the squared error.
