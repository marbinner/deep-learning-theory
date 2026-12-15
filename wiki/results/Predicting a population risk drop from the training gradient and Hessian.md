---
type: result
summary: "A fixed empirical gradient and Hessian can determine the first population risk drop to the exact update, with the start offset important at inverse sample size."
kind: theorem
rigor: proved
assumes: ["[[Empirical gradient descent near a population saddle]]"]
independent-of: [architecture]
uses: ["[[Quadratic forecast of a population risk drop]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use [[Empirical gradient descent near a population saddle]] with the reference start $\bar\theta$ and population Hessian $J$ there. Allow an actual start $\theta_0$ depending on the training sample with offset $\xi=O_{\mathbb P}(n^{-1/2})$. Use the force and spectral hypotheses of [[Time to a risk drop from a perturbed saddle with a weaker growing direction]] at this start. In particular the force scale is $n^{-\gamma}$, the selected curvature is $-\mu$, the selected growth factor is $\nu$ and its orthogonal projector is $Q$.

Consider the [[Quadratic forecast of a population risk drop|quadratic forecasts]]. They use the training gradient and Hessian **once**, without knowing the selected eigenspace, growth rate or force scale. Assume a deterministic level $r_n>0$.

1. If $r_n\to0$ and $nr_n\to\infty$, both the anchored and unanchored forecasts give the exact finite [[Time to a specified drop in population risk|first passage time]] with probability tending to one.
2. If $nr_n\to c\in(0,\infty)$, the same conclusion holds for the **anchored** forecast provided
   $$(\sqrt n\,\xi,n^\gamma\hat v)\ \Longrightarrow\ (U,V)$$
   where the two limiting vectors are polynomials in a common finite Gaussian vector, with zero constant terms in centered Gaussian coordinates.

Case 2 includes unperturbed starts, for which the two forecasts coincide. It also covers the four bias choices on three-bit parity zero, suppression, reinforcement and cancellation to first order.

> [!notation]
> - $\bar\theta$, $\hat v$ — fixed reference start and negative empirical gradient at the modified start.
> - $z_t$ — displacement in the affine recurrence.
> - $\xi$ — actual start minus reference start.
> - $c$, $U$, $V$ — limiting scaled level, offset and negative empirical gradient.
> - $\gamma$, $\mu$, $\nu$, $Q$ — exponent of the force scale, selected curvature magnitude, growth factor and projector.

## Proof

**Displacement estimates.** Write $u_t=\theta_t-\theta_0$, $M=I-\eta J$ and $s_t=n^{-\gamma}\nu^t$. On events of arbitrarily high probability, the sample Hessian at the actual start differs from $J$ by at most a constant times $1/\sqrt n$. This follows by bounding the atom frequency errors and the offset, exactly as in the [[Time to a risk drop from a perturbed saddle with a weaker growing direction|perturbed-start proof]].

We use that proof's displacement estimates for both $u_t$ and $z_t$. To see why the estimates apply, each recurrence has linear part $M$, forcing $\eta\hat v$ and a remainder at argument $u$ bounded by

$$C\big(n^{-1/2}\lVert u\rVert+\lVert u\rVert^2\big).$$

For $z_t$ the entire remainder is $\eta(J-\hat J)z_t$. On any interval $s_t\le A\sqrt{r_n}$ for fixed $A>0$ with $r_n\to0$, the induction there gives, uniformly on the interval,

$$\lVert u_t\rVert+\lVert z_t\rVert=O_{\mathbb P}(s_t),\qquad
u_t,\ z_t=\frac{\nu^t}{\mu}Q\hat v+o_{\mathbb P}(s_t)$$

where the second assertion applies to each vector from any diverging lower time cutoff. Indeed the accumulated remainder divided by $s_t$ is bounded on the high probability events by a constant times $s_t+t/\sqrt n$. This argument uses only the upper time bound $O(\log n)$ and the fact that the maximum $s_t$ tends to zero. It still applies at $nr_n\to c$.

**Scoring the displacements.** Taylor's formula for the population risk at the stationary reference gives

$$\Delta_t=-\xi^\top J u_t-\tfrac12 u_t^\top Ju_t+
O\big((\lVert\xi\rVert+\lVert u_t\rVert)^3\big).$$

For the anchored forecast replace $u_t$ by $z_t$ and $J$ by $\hat J$, omitting the cubic error. Before the crossing window one also has the sharper bound $|\Delta_t|\le C(\lVert\xi\rVert+\lVert u_t\rVert)\lVert u_t\rVert$ by integrating the population gradient. The analogous bound holds for the forecasts with $z_t$.

If $nr_n\to\infty$, in every fixed window around $s_t=\sqrt{r_n}$ both forecasts and the drop have common leading term $\nu^{2t}\lVert Q\hat v\rVert^2/(2\mu)$ with error $o_{\mathbb P}(r_n)$. The offset term is negligible. The pre-window bound excludes earlier crossings with arbitrarily high probability for sufficiently wide windows. The positive atomless limit of the scaled projected norm gives the same rounding argument as in the perturbed-start proof. This proves case 1.

**Inverse sample size, ordinary force.** Suppose now $nr_n\to c$ and $\gamma=1/2$. For each finite set of times, $\sqrt n\,u_t$ and $\sqrt n\,z_t$ converge jointly in distribution to two copies of the same vector

$$Z_t=\eta\sum_{j=0}^{t-1} M^j V.$$

Indeed the scaled remainder at any fixed step tends to zero in probability. Jointly with the offset, the drop and anchored forecast multiplied by $n$ thus have common limit

$$-U^\top J Z_t-\tfrac12 Z_t^\top J Z_t.$$

This polynomial cannot equal $c$ with positive probability. At the origin of the centered Gaussian support it vanishes, so subtracting $c>0$ gives a nonzero polynomial on that space. Its zero set has measure zero by the [[Canceling the initial force to first order triples the leading delay on three-bit parity|polynomial argument]]. Almost surely $QV\ne0$ and faster projections vanish by the force hypotheses. Thus $Z_t/\nu^t\to QV/\mu$ and the limiting drop tends to positive infinity. Choose a finite time by which the limiting sequence has crossed with arbitrarily high probability. On this finite set the crossing decisions agree with probability tending to one, since their joint limits agree and have no tie at the level.

**Inverse sample size, smaller force.** For $\gamma>1/2$ the relevant time now diverges. Center the window at the real time with $n^{1/2-\gamma}\nu^t=1$. On any subsequence pass to a further one along which the fractional part of this center converges. At a fixed integer step relative to the floor of this center put $a=\lim n^{1/2-\gamma}\nu^t>0$. The displacement estimates give the common limit $aQV/\mu$ after multiplying both displacements by $\sqrt n$. The scaled drops converge jointly to

$$a U^\top QV+\frac{a^2}{2\mu}\lVert QV\rVert^2.$$

Again the polynomial vanishes at the origin so there is no tie at $c$. For large positive window endpoints the quadratic term dominates almost surely. For negative endpoints far enough back, the pre-window bound multiplied by $n$ is arbitrarily small with arbitrarily high probability since $\sqrt n\,s_t$ is geometrically small. On the remaining finite window all decisions agree in the limit. This applies on a further subsequence of every subsequence, proving case 2.

At an unperturbed start the ordinary multivariate central limit theorem supplies the joint limit. The [[Initial biases select which directions grow at a population saddle|first three bias choices]] have linear limits by that same argument. For [[Canceling the initial force to first order triples the leading delay on three-bit parity|cancellation to first order]] the scaled force has a quadratic limit in the same jointly Gaussian statistics as the linear offset. ∎

> [!notation]
> - $u_t$, $M$, $s_t$, $Z_t$ — actual displacement, linearized population update, displacement scale and fixed-time limiting displacement.
> - $C$, $A$, $a$ — local bound, window multiplier and limiting growth multiplier.

## Remarks

Case 1 gives a predictor that can omit the reference. Case 2 retains its location through the cross term. [[An unknown saddle location can prevent prediction at inverse sample size]] gives a separate lower bound when the law may vary with sample size. Neither claim guarantees performance on a fixed large risk drop.
