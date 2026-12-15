---
type: result
summary: "On a rotated triple, the normalized growth rate approaches its ceiling at inverse logarithmic speed, with a Gumbel limit after centering its reciprocal gap."
kind: theorem
rigor: proved
assumes: ["[[Gaussian prefixes and matched hidden updates on a rotated triple]]", "[[Separate learning rates for the hidden layer and readout on a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[Gaussian prefixes and matched hidden updates on a rotated triple]] in fixed dimension. Write $\kappa_m$ for the magnitude of the most negative initial population curvature in the coordinates of [[When widening speeds up the first fall in population risk]]. This result holds both with fixed $\gamma>0$ and with $\gamma=1/m$.

The normalized rate falls short of its ceiling by a positive gap $\Delta_m$. Almost surely,

$$\Delta_m=\frac14-\frac{\kappa_m}{\beta\sqrt\gamma},
\qquad \lim_{m\to\infty}\Delta_m\log m=\frac{13d}{192}.$$

More precisely put

$$\alpha_d=\frac{13d}{96},\qquad
C_d=\frac4{\sqrt\pi}\exp\!\left(\frac{121d}{416}\right)
\frac{13}{175}\left(\frac{13}{134}\right)^{(d-3)/2}.$$

For every real $q$ the limit distribution is

$$\lim_{m\to\infty}\mathbb P\left\{
\frac{\alpha_d}{2\Delta_m}-\log m+\frac12\log\log m-\log C_d
\le q\right\}=\exp(-\exp(-q)).$$

Consequently the coefficient of $\log(nr_n)$ in the [[Time to a specified drop in population risk|time to a small drop in risk]] has two different large-width behaviors. With a fixed readout step $\eta$,

$$\frac{1}{2\log(1+\eta\kappa_m)}
\ \sim\
\begin{cases}
1/(2\log(1+\eta\beta\sqrt\gamma/4)) & \text{matched steps},\\
2\sqrt m/(\eta\beta) & \text{equal steps}.
\end{cases}$$

The timing interpretation takes the sample size to infinity first at each fixed width, with $r_n\to0$ and $nr_n\to\infty$. Sufficient step conditions for it at all sufficiently large widths are $\eta(9/16+\beta\sqrt\gamma/4)<2$ for matched steps or $\eta\,9/16<2$ for equal steps.

> [!notation]
> - $\kappa_m$, $\Delta_m$, $r_n$ — magnitude of leading negative curvature, gap in its normalized value and prescribed drop in risk.
> - $\alpha_d$, $C_d$, $q$ — leading coefficient of the single-unit gap, tail constant and distribution argument.

## Proof

**A single unit.** Relabel the latent coordinates so the first three carry the signal. For one standard Gaussian weight $w$ put $u=A^\top w$ and

$$\delta=\frac14-\left|\mathbb E_v\left[v_1v_2v_3\varphi'(u^\top v/\sqrt d)\right]\right|.$$

The gap is positive by [[The largest activation derivative correlation with a signed triple]]. It is invariant under sign changes in the first three entries of $u$. We analyze the sector where these entries are nonnegative. Its contribution to a gap probability is one eighth of the total.

Write $u=Z e+U$ for the decomposition along the unit vector $e=(1,1,1,0,\ldots,0)/\sqrt3$ and its perpendicular space. Before restricting to the sector, $Z$ and $U$ are independent standard Gaussians on their respective spaces. Set

$$a=Z/\sqrt{3d},\qquad \zeta_i=-2U_i/\sqrt d\ (1\le i\le3),\qquad
\xi=\sum_{j>3}U_j v_j/\sqrt d,\qquad Q(z)=1-\varphi'(z).$$

**Near the ceiling.** Along any sequence in this sector with $\delta\to0$ the signed coefficient inside the absolute value tends to $-1/4$. Moreover $a+\zeta_i+\xi\to+\infty$ for each $i$ and every choice of the remaining signs.

To prove both claims, hold the remaining signs fixed and difference $\varphi'$ over any one of the first three coordinates. The four differences from minus to plus are in $[0,1]$. In the coefficient, the two with matching other target signs enter with weight $1/8$ and the two with mixed signs enter with weight $-1/8$. To approach either extreme, every such four-term sum must approach that extreme since the support is finite. To approach $1/4$ both matching differences must tend to one. Then even the lowest upper endpoint has derivative tending to one and the highest lower endpoint has derivative tending to zero. Monotonicity forces both mixed differences to tend to one too, a contradiction. Approaching $-1/4$ forces both mixed differences to tend to one. Varying the differenced coordinate covers every vertex with two positive target signs and one negative. The derivative there tends to one only if the argument tends to positive infinity. These arguments are precisely the $a+\zeta_i+\xi$.

By symmetry and $\varphi'(-z)=1-\varphi'(z)$, for all sufficiently small gaps in the sector,

$$\delta=\frac14\left(\sum_{i=1}^3\mathbb E Q(a+\zeta_i+\xi)-\mathbb E Q(3a+\xi)\right).$$

We need a lower bound uniform in $U$. The second derivative $Q''(z)=12z/(1+4z^2)^{5/2}$ is positive and decreasing for $z>1/4$. All the arguments exceed this threshold for small enough gaps, as do the averages $a+\xi$ since $\sum_i \zeta_i=0$. In particular $a$ tends to infinity. Apply convexity first in $i$, then to $z\mapsto 3Q(a+z)-Q(3a+z)$ on the range of $\xi$, where the second derivative is positive. Since $\mathbb E\xi=0$,

$$\delta\ge\frac{3Q(a)-Q(3a)}4.$$

This bound is attained at $U=0$ for large $Z$.

**The correction at fixed transverse weight.** For any fixed $U$, as $Z\to+\infty$ the sector condition holds eventually and the coefficient tends to $-1/4$. Expand

$$Q(z)=\frac1{16z^2}-\frac3{256z^4}+O(z^{-6})\qquad(z\to+\infty).$$

Write $P_1=\sum_{i=1}^3 U_i^2$ and $P_2=\sum_{j>3}U_j^2$. The terms linear in the offsets cancel. Using $\sum_i \zeta_i^2=4P_1/d$ and $\mathbb E\xi^2=P_2/d$, the coefficient of $a^{-4}$ in the gap is

$$\frac14\left[\frac3{16d}\left(4P_1+(3-3^{-4})P_2\right)-\frac3{256}(3-3^{-4})\right].$$

Thus

$$\delta=\frac{\alpha_d}{Z^2}+\frac{F(U)}{Z^4}+O_U(Z^{-5}),\qquad
F(U)=-\frac{121d^2}{1536}+\frac{27d}{16}P_1+\frac{121d}{96}P_2.$$

**The one-unit tail.** Put $Y=\alpha_d/(2\delta)$. For fixed $U$ and any $\varepsilon>0$, the event of being in the sector with $Y>z$ is sandwiched, for large $z$, between the two conditions

$$Z>0,\qquad Z^2>2z+F(U)/\alpha_d\ \pm\ \varepsilon.$$

Indeed $Z$ must tend to positive infinity, and there $2Y=Z^2-F(U)/\alpha_d+o(1)$. By the uniform lower bound at $U=0$, the necessary condition with the minus sign and $F(0)$ in place of $F(U)$ holds uniformly in $U$.

Integration by parts in the standard normal tail gives $\mathbb P(Z>z)\sim\exp(-z^2/2)/(z\sqrt{2\pi})$ as $z\to\infty$. The sandwich, followed by $\varepsilon\to0$, therefore gives a conditional sector probability asymptotic to

$$\frac{\exp(-z)}{2\sqrt{\pi z}}\exp(-F(U)/(2\alpha_d)).$$

The uniform necessary condition bounds this probability divided by $\exp(-z)/\sqrt z$ by a constant. Integrate by dominated convergence, multiplying by eight for the sectors. The two squared lengths $P_1,P_2$ use independent Gaussian coordinates of dimensions $2,d-3$. For one standard normal, $\mathbb E\exp(-q Z^2/2)=(1+q)^{-1/2}$ for $q\ge0$, by a change of scale. This yields

$$\mathbb P(Y>z)\sim C_d\,z^{-1/2}\exp(-z),\qquad
C_d=\frac4{\sqrt\pi}\mathbb E\exp(-F(U)/(2\alpha_d)),$$

with the value in the statement.

**From one unit to width.** Let $Y_{(m)}$ be the largest of the first $m$ independent copies. At $z=\log m-\tfrac12\log\log m+\log C_d+q$, the product $m\mathbb P(Y>z)$ tends to $\exp(-q)$. Raising $1-\mathbb P(Y>z)$ to power $m$ gives the claimed distribution for the centered maximum. Also $Y_{(m)}/\log m\to1$ almost surely. Indeed, for $0<\varepsilon<1$ the probabilities of exceeding $(1+\varepsilon)\log m$ or falling below $(1-\varepsilon)\log m$ are summable over $m=2^k$. Use respectively $m\mathbb P(Y>z)$ and $\exp(-m\mathbb P(Y>z))$ at these cutoffs. Apply summability for a sequence of $\varepsilon$ tending to zero and interpolate by monotonicity.

The smallest single-unit gap is $\alpha_d/(2Y_{(m)})$. By [[Bounding the fastest growing direction by one hidden unit]], $\Delta_m$ is at least this gap and exceeds it by at most $O(\log m/(m\sqrt\gamma))$ almost surely. Even after multiplication by $\log^2 m$ the difference tends to zero in both step choices. Taking reciprocals thus changes the centered statistic by $o(1)$ almost surely, proving both gap claims.

Finally the largest positive curvature is bounded by the trace of the readout second moment plus $\beta\sqrt\gamma/4$, using the two blocks in [[When widening speeds up the first fall in population risk]]. That trace is the average of $\lVert w_j\rVert^2/(2d)+1/16$ and converges almost surely to $9/16$ by the strong law. This verifies the step condition eventually under the stated bounds. The fixed-width timing formula there applies separately at each stable width, with either choice of the ratio $\gamma$ at that width. Substitution gives the two equivalents. ∎

> [!notation]
> - $u$, $e$, $Z$, $U$, $a$ — unscaled latent weight, equal-weight direction, longitudinal coordinate, transverse component and scaled longitudinal coordinate.
> - $\delta$, $\zeta_i$, $\xi$, $Q$, $z$ — single-unit gap, transverse shift on the triple, contribution of the other signs, derivative deficit and scalar argument.
> - $P_1$, $P_2$, $F$ — squared lengths on and off the triple and fourth-order coefficient.
> - $v$ — vector of latent uniform signs.
> - $Y$, $\varepsilon$ — transformed single-unit gap, with parentheses indexing the running maximum, and positive tolerance.

## Remarks

The limit concerns a fixed dimension and the initial population curvature. The tail constant can be small, and the formula gives no accuracy guarantee at widths such as 8 or 32. The timing consequence gives neither a joint limit in sample size and width nor a prediction of the final population error.
