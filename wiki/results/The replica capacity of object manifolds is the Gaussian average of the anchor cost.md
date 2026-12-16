---
type: result
summary: "The inverse manifold capacity of random object manifolds at margin kappa is the Gaussian average of the squared distance from the field to the anchor point, exact in the thermodynamic limit within the replica-symmetric approximation."
rigor: heuristic
provenance: published
source: "[[chung2018classification]]"
locator: "Section III.1, Eq. (11); Appendix A, Eqs. (78)–(79); Section IV.1, Eq. (20)"
assumes: ["[[Random manifold directions and random balanced labels]]"]
independent-of: [initialization, objective, algorithm]
shows: []
quantity: ["[[Manifold capacity (definition)]]"]
uses: ["[[Object manifold]]", "[[Perceptron readout of object manifolds]]"]
models: ["[[Perceptron]]"]
architectures: []
review: draft
---

Under the conditions of [[Random manifold directions and random balanced labels]], the [[Manifold capacity (definition)|manifold capacity]] of a [[Perceptron readout of object manifolds]] reading $ P $ [[Object manifold|object manifolds]] of shape set $ \mathcal{S} $ in $ \mathbb{R}^{D+1} $, computed by a replica-symmetric calculation of the volume $ Z $ of separating weight vectors (Appendix A of [[chung2018classification]]; Eq. (10) of the source is the solution volume the calculation acts on), is exact in the thermodynamic limit within that approximation and given by

$$\alpha_{\mathrm{M}}^{-1}(\kappa) = \left\langle F(\vec{T}) \right\rangle_{\vec{T}}, \qquad F(\vec{T}) = \min_{\vec{V}} \left\{ \left\lVert \vec{V} - \vec{T} \right\rVert^{2} \;\middle|\; \vec{V} \cdot \vec{S} - \kappa \ge 0,\; \forall \vec{S} \in \mathcal{S} \right\},$$

with $ \vec{T} $ a $ (D+1) $-dimensional standard Gaussian vector and $ \vec{V} $ the signed fields induced by the solution vector. In the coordinates of Section IV.1, where the $ (D+1) $-th basis direction is the translation direction of the manifold, the capacity takes the form

$$\alpha_{\mathrm{M}}^{-1}(\kappa) = \int D\vec{t} \int Dt_{0} \, \frac{\left[ -t_{0} - \vec{t} \cdot \tilde{s}(\vec{t}, t_{0}) + \kappa \right]_{+}^{2}}{1 + \left\lVert \tilde{s}(\vec{t}, t_{0}) \right\rVert^{2}} ,$$

where $ \tilde{s}(\vec{t}, t_{0}) $ is the [[Manifold anchor radius (definition)|anchor point]] of the maximum-margin solution — the point of the convex hull of the shape that the solution selects — and the integral is over the $ D $-dimensional Gaussian field $ \vec{t} $ and the field $ t_{0} $ along the translation direction. When $ D = 0 $, or when every anchor point vanishes, the expression reduces to the Gardner result for points, $ \alpha_{0}(\kappa) $ (Eq. (9) of the source).

```quote
As shown in Appendix A, we prove that the general form of the inverse
capacity, exact in the thermodynamic limit, is:

$$\alpha_{\text{M}}^{-1}(\kappa)=\langle F(\vec{T})\rangle_{\vec{T}}$$

(11)

where $F(\vec{T})=\min_{\vec{V}}\left\{\left\|\vec{V}-\vec{T}\right\|^{2}\mid\,\vec{V}\cdot\vec{S}-\kappa\geq 0,\,\forall\vec{S}\in\mathcal{S}\right\}$ and $\left\langle\ldots\right\rangle_{\vec{T}}$ is an average over
random $D+1$ dimensional vectors $\vec{T}$ whose components are
i.i.d. normally distributed $T_{i}\sim\mathcal{N}(0,1)$. [...]

In this notation, the capacity, Eq. (16)-(17)
can be written as,

$$\alpha_{\text{M}}^{-1}(\kappa)=\int D\vec{t}\int Dt_{0}\frac{\left[-t_{0}-\vec{t}\cdot\tilde{s}(\vec{t},t_{0})+\kappa\right]_{+}^{2}}{1+\left\|\tilde{s}(\vec{t},t_{0})\right\|^{2}}$$

(20)

It is clear from this form that when $D=0$, or when all the vectors
in the affine subspace obey $\tilde{s}(\vec{t},t_{0})=0$ , the capacity
reduces to the Gardner result, Eq. (9).
```

> [!notation]
> - $F(\vec{T})$ — the cost of the field $ \vec{T} $: the squared distance from $ \vec{T} $ to the nearest field vector $ \vec{V} $ that satisfies every margin constraint $ \vec{V} \cdot \vec{S} \ge \kappa $ of the shape.
> - $\vec{V}$ — the signed fields induced by the solution vector on the basis directions of the manifold.
> - $D$ — the affine dimension of a manifold.

The source writes the Gaussian measure of a field component $ x $ as $ Dx = \frac{1}{\sqrt{2\pi}} e^{-x^{2}/2} \, \mathrm{d}x $, and the field components as $ \vec{t} $, $ t_{0} $.

## Derivation

The source computes the average of $ \log Z $, the volume of the space of weight vectors that satisfy every margin constraint, by the replica method (Section III.1): the fields induced by the solution vector split into quenched components, from the randomness of the manifold bases and labels, and entropic components, from the variability among solutions, and the replica-symmetric saddle point gives Eq. (11), derived in Appendix A of the source. The minimum over $ \vec{V} $ is a quadratic program whose solution is the anchor point of the maximum-margin solution; the KKT conditions (Section IV.1) show the anchor point $ \tilde{s} $ minimizes the overlap with $ \vec{v} $, and substituting the saddle point gives the integral form (20). The calculation is replica-symmetric: the source proves Eq. (11) within that approximation (Appendix A of the source), and does not analyse the stability of the replica-symmetric saddle point.

## Remarks

- The capacity is a functional of the shape $ \mathcal{S} $ only through the anchor-point statistics: the anchor point $ \tilde{s}(\vec{t}, t_{0}) $ is the point of the convex hull that the margin constraints select for each field, and the two measures $ R_{\mathrm{M}} $ and $ D_{\mathrm{M}} $ of [[Manifold anchor radius (definition)]] and [[Manifold anchor dimension (definition)]] are its summary statistics (Section IV.4 of the source).
- The same replica calculation in [[chung2016linear]] gives the capacity of $ D $-dimensional balls in closed integral form (Eq. (5) there) for the special case of a spherical shape set; the two expressions agree for that case.
- The result is a statement about the existence of a separating hyperplane, not about an algorithm that finds one: the source compares it with numerical maximum-margin simulations (Sections V and VI) and finds agreement.