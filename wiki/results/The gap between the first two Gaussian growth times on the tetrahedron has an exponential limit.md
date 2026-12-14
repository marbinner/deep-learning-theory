---
type: result
summary: For independent Gaussian starts, the first two growth times are separated on the scale of the inverse square of log width, with an exponential limiting distribution after rescaling.
rigor: proved
kind: lemma
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Width tending to infinity at a fixed depth]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]"]
independent-of: [objective, algorithm]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Take a two-layer network with three inputs and [[Independent Gaussian weights with a common scale|independent Gaussian starts]]. Compute the [[Growth time of a neuron on tetrahedral inputs|growth times on the tetrahedron]] from the $m$ standard normal four-vectors $\xi_j$ before scaling. Write $T_{(1)}$ and $T_{(2)}$ for the smallest and second smallest. With $c=2/\sqrt{3}$ and $\nu=\log m$, as the [[Width tending to infinity at a fixed depth|width tends to infinity]],

$$c\nu T_{(1)}\to1\quad\text{in probability},\qquad
\mathbb{P}\!\left(c\nu^2(T_{(2)}-T_{(1)})>z\right)\to\mathrm{e}^{-z}\quad(z\ge0).$$

The direction of the earliest four-vector approaches the set of unit vectors with all four magnitudes equal and sign product positive, in probability. These are statements about initialization alone.

> [!notation]
> - $\xi_j$ — standard Gaussian four-vector of unit $j$.
> - $\nu$ — natural logarithm of the width.
> - $z$ — nonnegative argument of the limiting survival probability.

## Proof

**Fastest directions.** In the leading equation for the growth time, let $Q=\sum_{k=1}^4 q_k^2$. While the solution is finite and nonzero,

$$Q'=8c\prod_{k=1}^4 q_k\le(c/2)Q^2,\qquad (1/Q)'\ge-c/2.$$

The bound follows from the arithmetic and geometric means of the squares. From unit norm the time to divergence is at least $2/c$. Equality holds at the eight balanced directions in the statement, since the field there is radial. The time tends to $2/c$ as the direction tends to any of these points. Indeed, near them the product is positive, the squares increase together and, for unit direction $U$, the time is

$$T(U)=\frac{1}{2c}\int_0^\infty\frac{\mathrm{d}\zeta}{\sqrt{\prod_{k=1}^4(U_k^2+\zeta)}}.$$

This follows by integrating in the common increment $\zeta$ of the squares. The integrand is bounded by a constant times $(1+\zeta)^{-2}$ there. We use the time to divergence also for exceptional directions, allowing infinity.

On any closed set of unit directions avoiding the eight points there is a uniform positive delay beyond $2/c$. The derivative inequality for $1/Q$ is strict at time zero on this compact set. By continuous dependence it retains a uniform strict margin for a common short interval. Integrating there and using the ordinary bound afterwards gives the delay. The same estimate bounds the norms uniformly through some time strictly beyond $2/c$.

**Tail of the inverse time.** Write one standard Gaussian four-vector as $\sqrt{2Y}\,U$. By polar coordinates the direction is uniform and independent of $Y$, whose density is $\rho\mathrm{e}^{-\rho}$ on the positive half-line. With $F=cT(U)/2\ge1$ we have $V=1/(cT(\xi))=Y/F$ by homogeneity. Thus

$$G(v)=\mathbb{P}(V>v)=\mathbb{E}\left[(1+Fv)\mathrm{e}^{-Fv}\right]\qquad(v>0).$$

The exceptional directions have probability zero. Every interval $[1,1+\delta]$ with $\delta>0$ has positive probability for $F$. Restricting the expectation to this interval for a lower bound and replacing $F$ by one for an upper bound gives $\log G(v)/v\to-1$.

In fact $-(\log G)'(v)\to1$. Differentiating under the expectation gives a numerator $\mathbb{E}[F^2v\mathrm{e}^{-Fv}]$ over $G(v)$. Exponential decay justifies differentiation locally at positive $v$. The portion with $F>1+\delta$ is negligible in both integrals after division by $G(v)$, by bounding the integrands there at $1+\delta$ for large $v$ and using $F\le1+\delta/2$ in the lower bound. On the remaining interval the ratio of integrands $F^2 v/(1+Fv)$ lies between $v/(1+v)$ and $1+\delta$. Let $\delta$ decrease to zero.

**First spacing.** Let $V_1,V_2$ denote the largest and second largest inverse times. Both divided by $\nu$ converge to one in probability. Indeed the expected number above $(1+\delta)\nu$ tends to zero and that above $(1-\delta)\nu$ tends to infinity for $0<\delta<1$. The latter count is binomial with variance at most its mean. Also the maximum of the $Y$ values divided by $\nu$ converges to one by the same argument. Thus the earliest unit has $F\to1$ in probability, proving the direction claim by the uniform delay.

The $G(V)$ values are independent uniforms on $(0,1)$. Given their second smallest value, the smallest is uniform between zero and that value, by the constant joint density of the original uniforms. Hence $\log G(V_2)-\log G(V_1)$ has the exponential law of mean one for every $m\ge2$. By the derivative limit and the mean value theorem, $V_1-V_2$ converges in distribution to that law. Finally

$$c\nu^2(T_{(2)}-T_{(1)})=\frac{\nu^2}{V_1V_2}(V_1-V_2),$$

which gives the claim. ∎

> [!notation]
> - $Q$ — sum of the four squared coordinates in the leading equation.
> - $U$ — unit direction of the four-vector.
> - $\zeta$ — common increment of the squared coordinates.
> - $\rho$ — argument of the density of half the squared norm.
> - $Y$ — half the squared norm of a standard Gaussian four-vector.
> - $F$ — growth time of the direction divided by the minimum possible time on the unit sphere.
> - $V$ — reciprocal of $c$ times the growth time, with subscripts one and two for its two largest values.
> - $G$ — survival function of the inverse time.
> - $v$ — positive argument of the survival function.
> - $\delta$ — positive tolerance.

## Remarks

In particular the first gap exceeds $\nu^{-3}$ with probability tending to one. The limiting exponential law has no mass at zero. The gap estimate alone says nothing about the sum of the contributions of the slower neurons.
