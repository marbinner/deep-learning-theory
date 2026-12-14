---
type: result
summary: With two vertices left the third direction tilts away from the other uncovered vertex. With one left, a scalar formula decides whether and when the fourth neuron grows.
rigor: proved
kind: lemma
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Successive growth times on tetrahedral inputs]]"]
uses: ["[[Successive growth times on tetrahedral inputs]]", "[[The residual on the tetrahedron selects one of three new directions]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

In the [[Successive growth times on tetrahedral inputs|successive growth calculation]] for fixed-width gradient flow, consider an interval with two or one uncovered vertices. Suppose a remaining neuron diverges in finite time. With two vertices left require that its two projections on them are distinct at the start of the interval.

The normalized direction tends to an isolated strict maximum of the current potential on the sphere. Orient by a simultaneous sign reversal if necessary so that the limiting output weight is positive. It is then $1/2$, and the unit input direction has one positive projection and three strictly negative ones. Its positive projection is on an uncovered vertex.

- With two left, the other uncovered projection divided by the positive one is $-2+\sqrt{3}$.
- With one left, the unit input direction is that vertex itself. For a survivor $(\alpha,v)$ at the start of this interval let $z=v^\top x_i$ on the last vertex and $\beta_0=\alpha\operatorname{sign}(z)$. The **additional** time until divergence is

$$\frac{4}{\sqrt{3}|z|(|z|+\sqrt{3}\beta_0)}$$

if $z\ne0$ and $|z|+\sqrt{3}\beta_0>0$. Otherwise it is infinite. This last test applies to every survivor, including those that never diverge.

> [!notation]
> - $\operatorname{sign}$ — sign of a real number, zero at zero.
> - $r$ — residual vector used on the current interval.
> - $\alpha$ — output coordinate of the rescaled neuron.
> - $v$ — input coordinates of the rescaled neuron.
> - $z$ — projection on the last vertex at the switch.
> - $\beta_0$ — output coordinate multiplied by the sign of that projection.

## Proof

As in the [[The residual on the tetrahedron selects one of three new directions|direction argument for the second arrival]], normalization gives gradient ascent on the sphere with clock derivative $\lVert q\rVert^2$ relative to $\tau$. At finite divergence this clock tends to infinity and the angular limit set is connected and consists of positive critical points. At each such point choose $\alpha>0$. Euler's identity in the output coordinate gives $\alpha=1/2$ and $\lVert v\rVert=\sqrt{3}/2$.

For two uncovered vertices call them $x_i,x_k$ and put $P=v^\top x_i$, $Q=v^\top x_k$. At a positive critical point $v$ is a positive multiple of $P^2x_i+Q^2x_k$. Both projections are nonzero since the inner product is $-1/3$. Taking the ratio with $u=Q/P$ gives

$$u(1-u^2/3)=u^2-1/3,\qquad (u-1)(u^2+4u+1)=0.$$

This finite list fixes the direction up to sign, so the connected limit set is a point. Interchange the vertices so $|P|\ge|Q|$. Positivity of the cubic gives $P>0$. The equal case has $P=Q=1/2$ by the norm of $x_i+x_k$. In the sphere clock the difference of the two projections has logarithmic absolute derivative

$$\alpha(P+Q)-4G_r(q)$$

for normalized $q$. This follows by subtracting the two projected angular equations. The difference stays nonzero since its equation is linear in the difference. At equality the derivative tends to $\alpha(1-1/4)>0$, impossible for a bounded difference. The same instability excludes a local maximum there, since the angular derivative in the tangent direction $x_i-x_k$ has positive eigenvalue. The remaining ratio is $-2+\sqrt{3}$. Both covered projections are negative by the expression for $v$. A positive global maximum exists by testing $x_i$ with positive output weight. The remaining candidates are equivalent by symmetry and finite in number, so each is a strict local maximum.

For one vertex the only positive critical direction up to simultaneous reversal has input parallel to $x_i$ and is the strict maximum in that orientation. Along the original rescaled flow write $Z=|v^\top x_i|$ and $\beta=\alpha\operatorname{sign}(z)$. A zero projection is stationary. Otherwise the sign stays fixed, perpendicular input coordinates are constant and

$$\beta'=Z^3/4,\qquad Z'=3\beta Z^2/4,\qquad Z^2-3\beta^2=z^2-3\beta_0^2.$$

If $Z+\sqrt{3}\beta$ starts nonpositive, it stays so since its derivative is $\sqrt{3}Z^2/4$ times itself. Thus $Z$ decreases and $\beta$ stays bounded. If positive, the derivative of $4/(\sqrt{3}Z(Z+\sqrt{3}\beta))$ is $-1$. Its denominator stays positive and can diverge only when the parameters do. Conversely divergence forces $\beta\to+\infty$ and $Z\to\infty$ by the invariant. This proves the stated time. ∎

> [!notation]
> - $P$, $Q$ — projections of the normalized neuron's input coordinates on the two uncovered vertices.
> - $u$ — ratio of the second projection to the first.
> - $Z$ — absolute projection along the last interval.
> - $\beta$ — signed output coordinate along the last interval.
