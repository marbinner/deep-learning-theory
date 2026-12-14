---
type: result
summary: Near the earliest Gaussian growth time, the total of the other neurons' prediction norms and the size of their combined prediction become comparable to the leader on different scales, separated by a factor of log width.
rigor: proved
kind: theorem
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Width tending to infinity at a fixed depth]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Effective number of contributing neurons]]"]
uses: ["[[The gap between the first two Gaussian growth times on the tetrahedron has an exponential limit]]", "[[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Many small neurons can raise the [[Effective number of contributing neurons|effective count]] while their predictions largely cancel. For [[Independent Gaussian weights with a common scale|independent Gaussian weights]] on the [[Tetrahedral inputs with unit labels|tetrahedron]], the sum of the other neurons' norms becomes comparable to the first neuron's norm when $m\varepsilon^2$ is of order one. Their combined prediction becomes comparable when $m\varepsilon^2$ is of order $\log m$.

Use the bias-free [[Two-layer network with an output scale|two-layer network]] with output scale one,

$$f(x)=\sum_{j=1}^m a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z.$$

Train both layers by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]]. Start unit $j$ at $\varepsilon\xi_j$ with four independent standard normals in $\xi_j$, output weight first. Take $m\to\infty$ with deterministic $\varepsilon>0$ such that $m\varepsilon^2=O(\log m)$. Put $\nu=\log m$ and order units by [[Growth time of a neuron on tetrahedral inputs|growth time]] $T_{(j)}=T(\xi_j)$ after drawing them. Write $v_j$ for the unit's four predictions, $C_j=\lVert v_j\rVert$ and $c=2/\sqrt{3}$.

For $q=(a,w)$ put $\psi_i(q)=a(w^\top x_i)^3$ and $\mu=\mathbb{E}\lVert\psi(\xi)\rVert$ for one unsorted standard normal four-vector. At scaled time $\tau=\varepsilon^2t=T_{(1)}-h\varepsilon$ for any fixed $h>0$, with probability tending to one this time is positive and the flow exists. The following limits hold in probability,

$$\frac{C_1}{\varepsilon^2}\to\frac{\sqrt{61}}{8h^2},\qquad
\frac{\sum_{j>1} C_j}{m\varepsilon^4}\to\mu,\qquad
\frac{\nu\sum_{j>1}v_{ji}}{m\varepsilon^4}\to4c\quad(i=1,\ldots,4).$$

In particular

$$\frac{N_{\mathrm{eff}}}{(1+8h^2\mu m\varepsilon^2/\sqrt{61})^2}\to1.$$

The limits are uniform in $h$ on each compact subinterval of $(0,\infty)$. For instance, if $m\varepsilon^2$ tends to infinity more slowly than $\log m$, the effective count tends to infinity even though removing every unit except the earliest at observation changes the output by a vanishing fraction of the leader's norm.

> [!notation]
> - $\xi_j$ — standard normal initialization vector, indexed by growth order after the draw, with $\xi$ a generic unsorted draw.
> - $\varepsilon$ — initial standard deviation of each parameter.
> - $\nu$ — natural logarithm of the width.
> - $a_j$ — output weight of unit $j$, with $a$ a generic output weight.
> - $z$ — scalar argument of the activation.
> - $v_j$ — the four predictions of unit $j$, with entry $v_{ji}$ at input $i$.
> - $\psi$ — vector of cubic responses including the output weight.
> - $\mu$ — mean norm of that vector at one standard Gaussian draw.
> - $h$ — time left before the earliest growth time in units of the initialization scale on the scaled clock.

## Proof

**Uniform control of the trajectories.** Fix the smallest $h$ under consideration and work through its observation time. Use $q_j=(a_j,w_j)/\varepsilon$ and $r_j=\lVert q_j\rVert_\infty$. Define the field $P(q)$ as the gradient of the mean of the four $\psi_i$, so $P_k(q)=c\prod_{i\ne k}q_i$ by the tetrahedral signs. In scaled time, at small $\varepsilon\max_j r_j$, the full equations give

$$q'_j=P(q_j)+E_j,\qquad
\lVert E_j\rVert\le \Lambda r_j^3\left(\varepsilon^2 r_j^2+\varepsilon^4\sum_k r_k^4\right).$$

Indeed the errors in replacing the activation and its derivative by their cubic approximations are of orders five and four. Each prediction has magnitude at most $3\sqrt{3}\,\varepsilon^4 r_j^4$ per unit, so the sum term bounds the error from the residuals. This is the field estimate in the [[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time|fixed-width proof]] with the sum retained. All bounds below use constants independent of width.

By the [[The gap between the first two Gaussian growth times on the tetrahedron has an exponential limit|Gaussian spacing lemma]], the end time multiplied by $\nu$ tends to $1/c$ in probability. With probability tending to one the gap exceeds $\nu^{-3}$ and unit one has positive sign product and minimum magnitude exceeding $0.9r_1$ at initialization. Also $\max_j\lVert \xi_j\rVert^2/(2\nu)\to1$ in probability. In using these convergences we may restrict to events with deterministic errors tending to zero, by choosing tolerances tending to zero sufficiently slowly.

Stop provisionally if $r_1=A/\sqrt{\varepsilon}$ or some $r_j=\nu^2$ for $j>1$, with $A$ a large fixed constant. Both bounds initially hold strictly. Up to the stop the relative field error, measured by $\lVert E_j\rVert/r_j^3$, is $O(\varepsilon)$ uniformly. Indeed the two size bounds give a residual term $O(\varepsilon^2+m\varepsilon^4\nu^8)=o(\varepsilon)$ under the stated scaling. We use here and below that $\varepsilon$ times any fixed power of $\nu$ vanishes.

Call a start balanced here if it has positive sign product and all magnitudes exceed $0.9$ times its maximum. For each such start, all magnitudes stay above $r_j/2$ up to the stop. To see this, work until a possible first violation. Each magnitude increases at rate bounded above and below by positive constants times $r_j^3$, since the leading product points outwards. The same holds almost everywhere for the maximum. Differences of squared coordinates have derivatives $O(\varepsilon r_j^4)$ since the leading terms cancel. Their change is $O(\varepsilon r_j^2)$ by integration in the increasing maximum. The initial spread is at most $(1-0.9^2)r_j(0)^2$, excluding a violation.

For the time $D(q)$ remaining in the leading equation on this region use the integral in the fixed-width proof. By homogeneity and smoothness on the normalized region,

$$\frac{1}{2cr_j^2}\le D(q_j)\le\frac{2}{cr_j^2},\qquad
\lVert\nabla D(q_j)\rVert=O(r_j^{-3}).$$

Since the leading derivative of $D$ is $-1$, throughout the interval

$$D(q_j)=T_{(j)}-\tau+O(\varepsilon/\nu).$$

For unit one the remaining time is at least $h\varepsilon$ before adding the error, so choosing $2/(cA^2)<h/2$ excludes the first stop. For other balanced starts the gap bound gives $r_j^2=O(\nu^3)$, excluding their stop too.

For the other starts scale space by dividing $q_j$ by $\sqrt{\nu}$ and use time $s=\nu\tau$. The new field is again $P$ up to an error bounded by a constant times $\varepsilon$ times the cube of the new norm. The initial norms are at most $\sqrt{2}+o(1)$ and the directions lie in a closed set separated from the eight fastest directions. On the unit sphere the spacing lemma's uniform delay argument bounds the leading solutions past $2/c$ on this set. By homogeneity the rescaled leading solutions are uniformly bounded through $s=1/c$ and a fixed interval beyond it. On a fixed larger ball the leading field is Lipschitz, so the Grönwall inequality bounds the difference by $O(\varepsilon)$ while in the ball and prevents exit. This gives $r_j=O(\sqrt{\nu})$ and excludes the remaining stops. Boundedness guarantees continuation to observation.

**The first unit.** At observation $D(q_1)=h\varepsilon+O(\varepsilon/\nu)$. Thus $r_1^2$ is of order $1/\varepsilon$. The spread of its squares is $O(\nu+\varepsilon r_1^2)=o(r_1^2)$. Dividing by $r_1$ gives the initial signs up to $o(1)$. At these signs $D=1/(2c)$, so $2ch\varepsilon r_1^2\to1$. As in the fixed-width calculation, $v_1/\varepsilon^2$ is, up to $o(1)$, a permutation of

$$\frac{1}{4c^2h^2}\left(3\sqrt{3},-\frac{1}{3\sqrt{3}},-\frac{1}{3\sqrt{3}},-\frac{1}{3\sqrt{3}}\right).$$

This gives the first norm. The estimates apply uniformly to the specified compact set of $h$.

**The sum of the other units.** The following estimates hold throughout the interval, including before the first unit grows. For a sufficiently small constant $\delta>0$, starts with $r_j(0)\le\delta\sqrt{\nu}$ stay below $2r_j(0)$ by integrating $r'_j\le \Lambda r_j^3$ for time at most $2/(c\nu)$. The number of larger starts is at most $m^{1-\alpha}$ with probability tending to one for some $\alpha>0$, by the Gaussian tail bound and Markov's inequality. The first unit belongs to this larger group with high probability since its initial squared norm divided by $2\nu$ tends to one by the spacing proof. Apart from that unit all trajectories have $r_j\le\nu^2$. Hence the larger starts other than the first contribute less than any fixed inverse power of $\nu$ to averages of fixed powers of $r_j$. The same applies to polynomials in their initial values, even including the first.

For the smaller starts write $u=r_j(0)$. Integration gives $q_j-\xi_j=O(\tau u^3)$ and then $q_j-\xi_j-\tau P(\xi_j)=O(\tau^2u^5+\varepsilon\tau u^3)$ since the field derivative is $O(u^2)$. Taylor expansion gives

$$\frac{v_{ji}}{\varepsilon^4}=\psi_i(\xi_j)+
\tau\,\nabla\psi_i(\xi_j)^\top P(\xi_j)
+O(\tau^2u^8+\varepsilon\tau u^6+\varepsilon^2u^6).$$

All initial moments used here have bounded sample averages with probability tending to one. Thus the average absolute remainder is $o(1/\nu)$ uniformly. In these initial polynomial averages we can restore the discarded starts and undo the sorting, by the preceding bounds. The empirical mean of $\psi_i$ is $o(1/\nu)$ in probability by centering and finite variance. The mean of the linear coefficient converges to its expectation by the law of large numbers. This expectation is the same at every vertex, since flipping two input coordinates permutes the vertices transitively and preserves the Gaussian law and the mean cubic response. Averaging over vertices therefore identifies the expectation as

$$\mathbb{E}\lVert P(\xi)\rVert^2=4c^2$$

by independence. Consequently, uniformly up to observation,

$$\frac{1}{m\varepsilon^4}\sum_{j>1}v_{ji}=4c^2\tau+o(1/\nu)$$

in probability. At observation $\nu\tau\to1/c$, giving the claimed signed sum.

The same expansion and the norm triangle inequality give $\sum_{j>1} C_j/(m\varepsilon^4)\to\mu$ since the mean norm of the correction vanishes. Moreover $\sum_{j>1}C_j^2/\varepsilon^4=O(m\varepsilon^4)=o(1)$ with probability tending to one, by the bound on the eighth moments. The first neuron thus determines the denominator of the effective count to leading order. Substitution proves the last limit since $\mu$ is finite and positive. ∎

> [!notation]
> - $P$ — gradient of the mean cubic response of a single unit.
> - $E_j$ — error in the rescaled gradient field for unit $j$.
> - $\Lambda$ — a positive bound independent of width, allowed to change between estimates.
> - $A$ — constant in the provisional upper bound for the first unit.
> - $D$ — remaining time for the leading equation at a point with positive sign product.
> - $s$ — scaled time multiplied by log width.
> - $\delta$ — small positive cutoff coefficient for initial sizes.
> - $\alpha$ — positive exponent bounding the fraction of large starts.
> - $u$ — maximum absolute coordinate of one smaller start.

## Remarks

The [[The first prediction on the tetrahedron switches from one neuron to the sum of many|first crossing result]] identifies when the smaller units set the time of the first prediction of a prescribed size.

The fixed-width error bound cannot simply be summed over a growing width. Most units here are far from divergence. Their norms depend on the actual initial cubic response, and their signed sum depends on its first change during training. The effective count measures contributions before cancellation. It does not count distinct learned directions.
