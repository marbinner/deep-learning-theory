---
type: result
summary: "The load at which a perceptron separates random object manifolds with a given margin lies between the point capacity at that margin and the point capacity plus the manifold dimension."
rigor: heuristic
provenance: published
source: "[[chung2018classification]]"
locator: "Section II, Eq. (7); Section III, Eqs. (8) and (9)"
assumes: ["[[Random manifold directions and random balanced labels]]"]
independent-of: [initialization, objective, algorithm]
shows: []
quantity: ["[[Manifold capacity (definition)]]"]
uses: ["[[Critical storage capacity]]", "[[Object manifold]]"]
models: ["[[Perceptron]]"]
architectures: []
review: draft
---

Under the conditions of [[Random manifold directions and random balanced labels]] — randomly oriented manifold subspaces, random balanced labels, the thermodynamic limit — the [[Manifold capacity (definition)|manifold capacity]] $ \alpha_{\mathrm{M}}(\kappa) $ of a [[Perceptron readout of object manifolds]] reading $ P $ [[Object manifold|object manifolds]] of affine dimension $ D $ in $ \mathbb{R}^{N} $ is bounded from below and above:

$$\alpha_{0}^{-1}(\kappa) \le \alpha_{\mathrm{M}}^{-1}(\kappa) \le \alpha_{0}^{-1}(\kappa) + D ,$$

where $ \alpha_{0}(\kappa) $ is the [[Critical storage capacity|critical storage capacity]] of a perceptron for $ P $ random points at margin $ \kappa $ ([[chung2018classification]], Eq. (9), the Gardner result). At zero margin the bounds read

$$\frac{1}{2} \le \alpha_{\mathrm{M}}^{-1}(\kappa=0) \le \frac{1}{2} + D ,$$

the bounds come from the two limits in which separability is exactly known: for $ r \to 0 $ the manifolds separate as their $ P $ centers do, giving the lower bound, and for $ r \to \infty $ the readout must lie in the null space of the basis directions of every manifold and the problem reduces to classifying the centers, giving the upper bound, $ C_D(P,N) = C_0(P,N - PD) $ (Eq. (6) of the source).

```quote
For general $D$-dimensional manifolds with finite size, the number
of dichotomies that are linearly separable will be lower bounded by
$C_{D}(P,N)$ and upper bounded by $C_{0}(P,N)$. We introduce the
notation, $\alpha_{\text{M}}(\kappa)$, to denote the maximal load
$\frac{P}{N}$ such that randomly labeled manifolds are linearly separable
with a margin $\kappa$, with high probability. Therefore, from the
above considerations, it follows that the critical load at zero margin,
$\alpha_{\text{M}}(\kappa=0)$, is bounded by,

$$\frac{1}{2}\leq\alpha_{\text{M}}^{-1}(\kappa=0)\leq\frac{1}{2}+D.$$ [...]
Under these assumptions, the bounds in Eq. (7)
can be extended to the linear separability of general manifolds with
finite margin $\kappa$, and characterized by the reciprocal of the
critical load ratio $\alpha_{\text{M}}^{-1}(\kappa)$,

$$\alpha_{0}^{-1}(\kappa)\leq\alpha_{\text{M}}^{-1}(\kappa)\leq\alpha_{0}^{-1}(\kappa)+D$$ [...]

where $\alpha_{0}(\kappa)$ is the maximum load for separation of
random i.i.d. points with a margin $\kappa$ given by the Gardner
theory [12],

$$\alpha_{0}^{-1}(\kappa)=\int_{-\infty}^{\kappa}Dt\,(t-\kappa)^{2}$$

with Gaussian measure $Dt=\frac{1}{\sqrt{2\pi}}e^{-\frac{t^{2}}{2}}$.
```

> [!notation]
> - $\alpha_{\mathrm{M}}(\kappa)$ — the manifold capacity: the maximal load at which randomly labelled manifolds are linearly separable with margin $\kappa$, with high probability.
> - $\alpha_{0}(\kappa)$ — the critical storage capacity of a perceptron for $ P $ random points at margin $\kappa$, the Gardner result ([[Critical storage capacity]]).
> - $D$ — the affine dimension of a manifold.
> - $r$ — the scale factor of the manifold in the source's counting argument: the manifold is scaled about its center by $r$, shrinking to a point as $r \to 0$ and spanning its affine subspace as $r \to \infty$.
> - $C_{D}(P, N)$ — the number of dichotomies of $ P $ manifolds of the same affine dimension, in the neural state space, that a linear hyperplane can realize; $ C_0(P, N) $ is the same count for $ P $ points.
> - $D_{\mathrm{tot}}$ — the rank of the union of the affine displacement vectors of the $ P $ manifolds; it equals the smaller of the product of the manifold dimension and the number of manifolds, and the neural dimension, when the basis vectors are in general position.

## Derivation

The source derives the bounds by counting (Section II): it provides lower and upper bounds on the number of linearly realizable dichotomies by considering the limits $r \to 0$ and $r \to \infty$ of a scaling factor of the manifolds. In the limit $r \to 0$ the linear separability of $P$ manifolds becomes equivalent to the separability of the $P$ centers, in general position in $\mathbb{R}^N$, which gives the lower bound; in the limit $r \to \infty$ the manifolds span complete affine subspaces, the weight vector must lie in the null space of dimension $N - D_{\mathrm{tot}}$ of the union of the affine displacement vectors, and with the basis vectors in general position $D_{\mathrm{tot}} = \min(DP, N)$, so that separability of the $D$-dimensional affine subspaces is related to that of a finite set of points by $C_D(P,N) = C_0(P, N - PD)$ (Eq. (6)), giving the upper bound; for finite-size manifolds the dichotomy count lies between the two, giving Eq. (7) at zero margin. The extension to a finite margin (Section III, Eq. (8)) adds the randomness assumptions of [[Random manifold directions and random balanced labels]]: the basis vectors are i.i.d. Gaussian, the labels random and balanced, and the limit thermodynamic; the point capacity $ \alpha_0(\kappa) $ is the Gardner volume computation for points (Eq. (9)).

## Remarks

- The bounds are counting bounds: they hold under the general-position conditions the source states (centers and basis vectors in general position), not as a theorem for every ensemble. The gap of $ D $ is "overly loose" for the large $ D $ the source has in mind, and the replica calculation of [[chung2018classification]] closes it ([[Manifold capacity (definition)]]).
- The lower bound at zero margin, $ \alpha_{\mathrm{M}}^{-1}(0) \ge \frac{1}{2} $, says the manifold capacity can be no worse than the point capacity: separating $ P $ points with a hyperplane through the origin is possible up to $ P/N = 2 $ (Gardner), i.e. $ \alpha_0^{-1}(0) = \frac{1}{2} $, and the bound excludes $ \alpha_{\mathrm{M}}^{-1}(0) < \frac{1}{2} $.
- The upper bound is the $ D $-dimensional statement of the $ r \to \infty $ limit computed in [[chung2016linear]]: unbounded manifolds force the readout into the $ N - PD $-dimensional null space of all the basis directions and the problem becomes the classification of $ P $ centers in that space; for line segments ($ D = 1 $) this is $ P = \alpha_0(\kappa)(N - P) $ and $ \alpha_1^{-1}(\kappa, \infty) = \alpha_0^{-1}(\kappa) + 1 $, and for $ D $-dimensional balls $ \alpha_D^{-1}(\kappa, \infty) = \alpha_0^{-1}(\kappa) + D $.