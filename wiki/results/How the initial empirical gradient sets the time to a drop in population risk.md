---
type: result
kind: theorem
rigor: proved
summary: At a population saddle, the empirical gradient projected onto the fastest growing directions predicts the exact update of a small population risk drop with probability tending to one.
assumes: ["[[Empirical gradient descent near a population saddle]]"]
independent-of: [architecture]
quantity: ["[[Time to a specified drop in population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Under [[Empirical gradient descent near a population saddle]], predict the [[Time to a specified drop in population risk|first update with a population risk drop]] of at least $r$ by rounding up

$$\hat T(r)=\frac{\log(2\kappa r/\lVert P\hat h\rVert^2)}{2\log\rho}.$$

Set the forecast to infinity when $P\hat h=0$. For a deterministic level $r_n\to0$ with $n r_n\to\infty$,

$$\mathbb P\{\tau(r_n)=\lceil\hat T(r_n)\rceil<\infty\}\to1.$$

In particular $\tau(r_n)-\log(nr_n)/(2\log\rho)$ stays bounded in probability. For every sufficiently small **fixed** $r>0$, the weaker conclusion holds that $\tau(r)-\log(n)/(2\log\rho)$ stays bounded in probability.

> [!notation]
> - $\hat T$ — predicted crossing time before rounding.

## Proof

Write $O_{\mathbb P}(1)$ for quantities bounded in probability. This means the probability of exceeding a sufficiently large bound in absolute value can be made arbitrarily small for all large $n$. Write $o_{\mathbb P}(1)$ for quantities tending to zero in probability.

**The perturbation persists.** Write $u_t=\theta_t-\theta_0$ and $M=I-\eta J$. On a fixed sufficiently small ball, Taylor expansion gives

$$u_{t+1}=M u_t+\eta\hat h+e_t,\qquad
\lVert e_t\rVert\le C\left(\lVert u_t\rVert^2+\xi_n\lVert u_t\rVert\right),$$

where $\xi_n$ is the sum of the absolute differences between empirical and true atom probabilities. Indeed the third derivatives on a closed smaller ball are bounded for all atoms, and the Hessian discrepancy at the start is at most a constant times $\xi_n$. Each frequency has variance at most $1/(4n)$. Thus $\sqrt n\,\xi_n=O_{\mathbb P}(1)$ and also $\sqrt n\,\hat h=O_{\mathbb P}(1)$. The same $\hat h$ enters every step.

By the multivariate central limit theorem for the independent bounded initial gradients, $\sqrt n P\hat h$ converges in distribution to a centered Gaussian with at least one positive variance direction. Indeed the mean is zero by stationarity and the covariance is that of a single projected negative loss gradient, nonzero by assumption. The limiting norm is positive almost surely and has no atoms, as follows by conditioning on all but one nonconstant coordinate in a covariance eigenbasis.

Put $s_t=\rho^t\lVert P\hat h\rVert/\kappa$. Both $\sqrt n\,s_0$ and its reciprocal are bounded in probability. In what follows discard the event of zero projection, whose probability tends to zero. The matrix $M$ is symmetric with norm $\rho>1$. Its norm on the orthogonal complement of the range of $P$ is at most some $\nu$ with $1\le\nu<\rho$, by the step size assumption and finite dimension.

**Alignment.** Use $r_n=r$ for the fixed-level case too. Choose the intermediate update $t_0=\lfloor\log(n r_n)/(4\log\rho)\rfloor$. Then $t_0\to\infty$, $\rho^{t_0}/\sqrt n\to0$ and $\rho^{2t_0}/(n r_n)\to0$. Up to $t_0$ the difference between $u_t$ and the affine iterate $\eta\sum_{j=0}^{t-1}M^j\hat h$ is bounded by

$$C_1\left(\frac{\rho^{2t}}{n}+\frac{t\rho^t}{n}\right)$$

on events of arbitrarily high probability, with the constant chosen for that probability. To see this, first bound $\sqrt n(\xi_n+\lVert\hat h\rVert)$ by a fixed constant there. The affine iterate has norm at most $C_2\rho^t/\sqrt n$ by geometric summation. Assume the iterates up to step $t-1$ have norm at most twice this bound. Substitution in $\sum_{j<t}\rho^{t-1-j}\lVert e_j\rVert$ gives the displayed error by summing a geometric progression and a constant. It is uniformly smaller than the affine norm **bound** for large $n$, closing the induction within the ball.

The projected affine iterate equals $(\rho^t-1)P\hat h/\kappa$. The complementary part has norm at most $\eta t\nu^t\lVert\hat h\rVert$. Consequently,

$$\frac{\lVert u_{t_0}-\rho^{t_0} P\hat h/\kappa\rVert}{s_{t_0}}=o_{\mathbb P}(1).$$

Stationarity and the bound on the earlier iterates give $\max_{t\le t_0}|\Delta_t|/r_n=o_{\mathbb P}(1)$.

**Growth up to a small level.** From $t_0$ onward compare with $\rho^t P\hat h/\kappa$, now evolving homogeneously. As long as $\lVert u_j\rVert\le2s_j$ for $t_0\le j<t$, summing the recurrence from $t_0$ gives

$$\frac{\lVert u_t-\rho^t P\hat h/\kappa\rVert}{s_t}
\le \frac{\lVert u_{t_0}-\rho^{t_0} P\hat h/\kappa\rVert}{s_{t_0}}
+ C_3\left(\frac{\lVert\hat h\rVert}{s_{t_0}}+(t-t_0)\xi_n+s_t\right).$$

Here $\sum_{j=t_0}^{t-1}\rho^{t-1-j}s_j^2\le s_t^2/(\rho-1)$, and the fixed force is bounded by a geometric sum. The constant $C_3$ depends only on the local problem. The first ratio on the right vanishes in probability, as does $\lVert\hat h\rVert/s_{t_0}$. For $s_t$ below any fixed bound the last update under consideration is $O(\log n)$ with probability tending to one. Hence the term involving $\xi_n$ vanishes uniformly. Choose a fixed sufficiently small $c>0$. Induction now gives the assumed bound with probability tending to one for all $t\ge t_0$ with $s_t\le c$, with $2c$ within the ball.

At the start the population risk has zero gradient and Hessian $-\kappa I$ on the projected space. Its Taylor expansion therefore yields, uniformly on that interval,

$$\Delta_t=\frac{\kappa}{2}s_t^2\big(1+o_{\mathbb P}(1)+O(s_t)\big).$$

**First passage.** Shrink $c$ so the relative error is at most $1/2$ with probability tending to one. At all steps with $s_t^2\le r_n/\kappa$ the drop after $t_0$ is then too small. By the first step with $s_t^2\ge4r_n/\kappa$ the level is reached, provided $2\rho\sqrt{r_n/\kappa}\le c$. This holds for every sufficiently small fixed level as well. Solving these two inequalities for $t$ proves the bounded fluctuations in time, using tightness of $\sqrt n\,s_0$ and its reciprocal.

For a shrinking level the relative error throughout this crossing window tends to zero in probability. The leading term divided by $r_n$ equals $\rho^{2(t-\hat T(r_n))}$. Rounding up therefore locates the first passage exactly except possibly when the forecast approaches an integer. That exception has vanishing probability as the allowed distance to an integer tends to zero. Indeed $\hat T(r_n)$ is a deterministic shift plus a continuous function of $\sqrt n\lVert P\hat h\rVert$ with a continuous limiting distribution for the random part. Along any subsequence the deterministic shifts modulo one have a converging further subsequence, and the shifted limit assigns no mass to the integers. This proves the claim. ∎

> [!notation]
> - $u_t$, $M$, $e_t$ — displacement, linearized population update and remainder.
> - $\xi_n$, $s_t$, $\nu$ — total absolute frequency error, leading displacement size and a growth bound on the complementary space.
> - $c$, $C$, $C_1$, $C_2$, $C_3$ — small radius and positive bounds in the proof.

## Remarks

The prediction uses the population Hessian as well as a sample gradient. It concerns a first improvement near a saddle. It gives no guarantee of a good final predictor, or of accuracy at a fixed level outside that neighborhood. A fresh batch at each step would change the forcing term.
