---
type: result
summary: A diverging neuron in the residual equation points towards one of three strict maxima if its projections on the other three vertices start distinct.
rigor: proved
kind: lemma
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Residual growth time on tetrahedral inputs]]"]
uses: ["[[Residual growth time on tetrahedral inputs]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use the fixed-width, vanishing-initialization setup of the [[The first neuron on the tetrahedron leaves a nonzero residual|plateau lemma]]. Consider step two of the [[Residual growth time on tetrahedral inputs|residual growth equation]] on the [[Tetrahedral inputs with unit labels|tetrahedron]], with $r^\star=(7,63,63,63)/61$. Suppose the trajectory diverges in finite time and the three projections of its initial $v$ on vertices two through four are pairwise distinct.

Normalize $(\alpha,v)$ to unit norm and choose the simultaneous sign with $\alpha>0$ near divergence. Then $\alpha\to1/2$ in this normalization. The four projections of the unit input direction converge to a positive multiple of

$$(-3/\sqrt{5},\,2+3/\sqrt{5},\,-1,\,-1)$$

up to permuting the last three entries. The multiple makes the sum of squares $4/3$. Each of these directions, together with the limiting output coordinate, gives an isolated strict maximum of $G_{r^\star}$ on the unit sphere. The largest signed prediction is at a vertex other than the first.

## Proof

**Direction flow.** Abbreviate $G_{r^\star}$ by $G$. Put $N=\lVert q\rVert$, $U=q/N$ and $\mathrm ds/\mathrm d\tau=N^2$. Homogeneity of degree four gives

$$\frac{\mathrm dN}{\mathrm d\tau}=4G(U)N^3,\qquad
\frac{\mathrm dU}{\mathrm ds}=\nabla G(U)-4G(U)U.$$

The second equation is gradient ascent on the sphere. The derivative of $G(U)$ with respect to $s$ is squared angular speed. Divergence requires $G(U)>0$ eventually, and $s\to\infty$ since $\mathrm d\log N/\mathrm ds=4G(U)$ is bounded. All limit points are stationary. Indeed the squared speed has finite integral and bounded derivative by smoothness on the compact sphere, hence tends to zero.

**Positive critical points.** At such a point write $U=(\alpha,v)$ with $\alpha>0$, using the simultaneous sign symmetry. Multiplying the output equation by $\alpha$ gives $G(U)=4G(U)\alpha^2$. Thus $\alpha=1/2$ and $\lVert v\rVert=\sqrt{3}/2$. For $z_i=v^\top x_i/\lVert v\rVert$,

$$\sum_i z_i=0,\qquad \sum_i z_i^2=4/3.$$

Conversely these constraints describe all such projections, since the tetrahedral projection map is a scaled isometry onto the zero-sum subspace. Up to a positive factor the angular objective there is $\sum_i \mu_i z_i^3$ with $(\mu_1,\mu_2,\mu_3,\mu_4)=(1/9,1,1,1)$. Lagrange multipliers give

$$\mu_i z_i^2=A z_i+C,\qquad A=\frac34\sum_i \mu_i z_i^3>0.$$

If the last three projections are equal, the cubic vanishes. Otherwise they are two roots, a singleton $\chi$ and a repeated root $\omega$. Hence $A=\chi+\omega$, $C=-\chi\omega$ and $z_1=-\chi-2\omega$. The first equation gives

$$5\chi^2+20\chi\omega+11\omega^2=0,\qquad
\chi/\omega=-2\pm3/\sqrt{5}.$$

Neither root can be zero. This leaves finitely many positive critical points including both orientations. The set of limit points of the continuous direction trajectory is connected, being the intersection of nested compact connected closures of tails. It is therefore a singleton. In particular one simultaneous sign choice works near the limit.

**Excluding a repeated larger root.** When $\omega>0$ the condition $A>0$ forces $\chi/\omega=-2+3/\sqrt{5}$, so $\omega>\chi$. For any two of the last three indices the unnormalized projection difference obeys a scalar linear equation. In fact, with $q=(\alpha,v)$ in the original scaled variables, the tetrahedral inner products give

$$\frac{\mathrm d}{\mathrm d\tau}\big(v^\top(x_i-x_k)\big)
=\alpha\,\frac{63}{61}\big((v^\top x_i)^2-(v^\top x_k)^2\big).$$

Distinct projections therefore stay distinct. Returning to $U=(\alpha,v)$ on the sphere and dividing by the input norm gives, wherever that norm is positive,

$$\frac{\mathrm d}{\mathrm ds}\log|z_i-z_k|
=\alpha\lVert v\rVert\frac{63}{61}\left(z_i+z_k-\frac34\sum_j \mu_j z_j^3\right).$$

For the pair tending to $\omega$ the bracket tends to $2\omega-A=\omega-\chi>0$. A bounded difference cannot grow at this logarithmic rate indefinitely. Thus $\omega<0$, forcing the other root ratio and giving the displayed vector.

Finally a global maximum exists and is positive, for example by testing the direction of vertex two with $\alpha>0$. The case $\omega>0$ cannot maximize since splitting the two repeated roots in opposite directions is tangent to both constraints and the constrained Hessian of the cubic on this vector has sign $2\omega-A>0$. All remaining candidates are equivalent by symmetry. They form a finite set of global maxima, so each is strict locally. ∎

> [!notation]
> - $\alpha$ — the rescaled output weight of a neuron in the growth equation.
> - $r$ — label minus prediction on the four vertices, with $r^\star$ the fixed residual in step two.
> - $v$ — input weight vector of the rescaled or normalized neuron.
> - $N$ — length of the four rescaled parameters.
> - $U$ — their normalized direction, with coordinates $\alpha,v$ when working on the sphere.
> - $s$ — time on the sphere obtained by integrating the squared length.
> - $z_i$ — projection of the unit input direction on vertex $i$.
> - $\mu_i$ — residual weight divided by $63/61$.
> - $A$ — multiplier of the projection in the stationary equation.
> - $C$ — constant term in the stationary equation.
> - $\chi$ — singleton among the last three projections at stationarity.
> - $\omega$ — repeated value among those projections.
