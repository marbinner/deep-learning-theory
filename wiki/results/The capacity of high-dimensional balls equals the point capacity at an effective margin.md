---
type: result
summary: "The capacity of D-dimensional balls of radius R equals the point capacity at the effective margin kappa plus R times the square root of D for large D and small radius, and vanishes as (1 + R^-2)/D for larger radii."
rigor: heuristic
provenance: published
source: "[[chung2016linear]]"
locator: "Section \"$D$-dimensional balls\"; the zero-margin line-segment formula is in Section \"Line segments\""
assumes: ["[[Random manifold directions and random balanced labels]]"]
independent-of: [initialization, objective, algorithm]
shows: []
quantity: ["[[Manifold capacity (definition)]]"]
uses: ["[[Object manifold]]", "[[Critical storage capacity]]"]
models: ["[[Perceptron]]"]
architectures: []
review: draft
---

For $ P $ [[Object manifold|object manifolds]] that are $ D $-dimensional balls of radius $ R $ in $ \mathbb{R}^{N} $, with centers and basis vectors whose components are i.i.d. Gaussians with zero mean and unit variance, and random binary labels (the conditions of [[chung2016linear]] for its ball model), the [[Manifold capacity (definition)|manifold capacity]] is, in the limit $ D \gg 1 $,

$$\alpha_{D}(\kappa, R) \approx \alpha_{0}\left( \kappa + R \sqrt{D} \right)$$

when the radius is small, scaling as $ R \propto D^{-1/2} $: the problem of separating $ P $ high-dimensional balls with margin $ \kappa $ is equivalent to separating $ P $ points with the effective margin $ \kappa + R \sqrt{D} $, the distance of the center from the margin plane. When the radius is larger the capacity vanishes as

$$\alpha_{D}(0, R) \approx \frac{1 + R^{-2}}{D},$$

and when $ R \to \infty $ it is $ \alpha_{D}^{-1}(\kappa, \infty) = \alpha_{0}^{-1}(\kappa) + D $: the readout must lie in the null space of the $ D $ basis vectors of every manifold. At zero margin the capacity of a line segment — the one-dimensional case — is the analytic expression $ \alpha_{1}^{-1}(0, R) = \frac{1}{2} + \frac{2}{\pi} \arctan R $, so the capacity falls from $ \alpha_1(0, 0) = 2 $ at $ R = 0 $ to $ \alpha_1(0, \infty) = \frac{2}{3} $ for unbounded lines.

```quote
In a number of realistic problems, the dimensionality $D$ of the
object manifolds could be quite large. Hence, we analyze the limit
$D\gg 1$. In this situation, for the capacity to remain finite, $R$
has to be small, scaling as $R\propto D^{-\frac{1}{2}}$, and the
capacity is $\alpha_{D}(\kappa,R)\approx\alpha_{0}(\kappa+R\sqrt{D})$.
In other words, the problem of separating $P$ high dimensional balls
with margin $\kappa$ is equivalent to separating $P$ points but
with a margin $\kappa+R\sqrt{D}$. [...] When $R$ is larger, the capacity vanishes
as $\alpha_{D}(0,R)\approx\left(1+R^{-2}\right)/D$. [...]

$$\alpha_{D}^{-1}(\kappa,\infty)=\alpha_{0}^{-1}(\kappa)+D$$

which
indicates that $\mathbf{w}$ must be in the null space of the $PD$
basis vectors $\left\{\mathbf{u}_{i}^{\mu}\right\}$ in this limit. [...]

We see this most simply at zero margin, $\kappa=0$. In this case,
Eq. (3) reduces to a simple analytic expression
for the capacity: $\alpha_{1}^{-1}(0,R)=\frac{1}{2}+\frac{2}{\pi}\arctan R$
(SM). The capacity is seen to decrease from $\alpha_{1}(0,R=0)=2$
to $\alpha_{1}(0,R=1)=1$ and $\alpha_{1}(0,R=\infty)=\frac{2}{3}$
for unbounded lines.
```

> [!notation]
> - $\alpha_{D}(\kappa, R)$ — the capacity of $ D $-dimensional balls of radius $ R $ at margin $ \kappa $.
> - $\alpha_{0}(\kappa)$ — the critical storage capacity of a perceptron for $ P $ random points at margin $ \kappa $, the Gardner result ([[Critical storage capacity]]).

## Derivation

The source computes the capacity by a replica-symmetric calculation of the volume of the space of perceptron solutions that satisfy the margin constraints (Eq. (4) of the source), split into three regimes — interior, touching and fully embedded manifolds — and integrated over the chi distribution of the field norms (Eq. (5) of the source). The high-dimensional limits follow from that expression: for $ D \gg 1 $ and $ R \propto D^{-1/2} $ the closest point of the ball to the margin plane is at distance $ R\sqrt{D} $ from the center, giving the effective-margin form; for larger $ R $ the readout must be orthogonal to a significant fraction of the manifold directions, which costs the effective dimension; for $ R \to \infty $ the readout lies in the $ N - PD $-dimensional null space of all the basis directions and the problem reduces to classifying the centers.

## Remarks

- The result is a replica calculation, not a proof: the derivations are given in the supplementary material of the source, and the source checks them against numerical simulations, finding agreement even at $ N = 200 $ (Fig. 1 and Fig. 2 of the source).
- The effective-margin picture is the special case, for a spherical shape set, of the anchor-geometry result of [[chung2018classification]] (Eq. (32) there), which generalizes it to arbitrary shapes through the anchor radius and dimension.
- The zero-margin line-segment formula $ \alpha_{1}^{-1}(0, R) = \frac{1}{2} + \frac{2}{\pi} \arctan R $ is the simplest exact expression of the manifold capacity: it interpolates between the point capacity $ \alpha_1(0, 0) = 2 $ (inverse capacity $ \frac{1}{2} $) and the capacity $ \alpha_1(0, \infty) = \frac{2}{3} $ of unbounded lines (inverse capacity $ \frac{3}{2} $), and its inverse is the case the bounds of [[chung2018classification]] sandwich between $ \frac{1}{2} $ and $ \frac{1}{2} + D $.