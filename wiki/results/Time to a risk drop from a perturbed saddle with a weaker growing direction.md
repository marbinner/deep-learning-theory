---
type: result
summary: "When the force along the fastest directions is suppressed, a slower eigenvalue or a smaller residual gradient can set the first population risk drop."
kind: theorem
rigor: proved
assumes: ["[[Empirical gradient descent near a population saddle]]"]
independent-of: [architecture]
quantity: ["[[Time to a specified drop in population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Take [[Empirical gradient descent near a population saddle]] as the reference setup, with reference start $\bar\theta$, population Hessian $J$ there and fastest linearized growth factor $\rho$. For the actual run change only the start, allowing it to depend on the sample, with $\lVert\theta_0-\bar\theta\rVert=O_{\mathbb P}(n^{-1/2})$. Put $\hat v=-\nabla\hat R(\theta_0)$.

Choose a negative eigenvalue $-\mu$ of $J$ with $\mu>0$. Put $\nu=1+\eta\mu$. Let $Q$ project onto its eigenspace and $Q_+$ onto the sum of eigenspaces with strictly more negative eigenvalues. Assume that for $\varepsilon_n=n^{-\gamma}$,

- $\hat v=O_{\mathbb P}(\varepsilon_n)$, and $\lVert Q\hat v\rVert/\varepsilon_n$ converges in distribution to a positive random variable with no atoms.
- Either $\nu=\rho$ and $\gamma\ge1/2$, or $\nu<\rho<\nu^2$, $\gamma=1/2$ and $Q_+\hat v=O_{\mathbb P}(\varepsilon_n^2)$.

For deterministic $r_n\to0$ with $n r_n\to\infty$, the [[Time to a specified drop in population risk|first passage time from the actual start]] satisfies, with probability tending to one,

$$\tau(r_n)=\left\lceil
\frac{\log(2\mu r_n/\lVert Q\hat v\rVert^2)}
{2\log\nu}\right\rceil<\infty.$$

A forecast with zero projected norm counts as infinite. The conclusion also holds replacing $Q\hat v$ in the forecast by a vector differing from it by $o_{\mathbb P}(\varepsilon_n)$.

> [!notation]
> - $\bar\theta$, $\hat v$ — fixed reference start and negative empirical gradient at the modified start.
> - $\mu$, $\nu$ — magnitude of the selected negative eigenvalue and its growth factor per update.
> - $Q$, $Q_+$ — orthogonal projections onto the selected space and onto the faster spaces combined.
> - $\varepsilon_n$, $\gamma$ — scale of the initial force and its decay exponent.

## Proof

Use the probability order notation of [[How the initial empirical gradient sets the time to a drop in population risk]]. In particular, $O_{\mathbb P}$ of a scale means bounded in probability after division by it, and $o_{\mathbb P}$ means convergence to zero in probability after division.

**Expansion about the changed start.** With $u_t=\theta_t-\theta_0$, $M=I-\eta J$, the Taylor expansion on a small fixed ball gives

$$u_{t+1}=Mu_t+\eta\hat v+e_t,\qquad
\lVert e_t\rVert\le C\left(n^{-1/2}\lVert u_t\rVert+\lVert u_t\rVert^2\right)$$

on events of arbitrarily high probability, with a finite constant chosen for the event. The initial empirical Hessian differs from $J$ by at most a constant times the sum of the absolute atom frequency errors plus the displacement of the start. Both are $O_{\mathbb P}(n^{-1/2})$. This bound is uniform in the ball for the frequency term, so no independence of the initialization and sample is needed. The third derivatives are bounded there. The population gradient at the changed start is also $O_{\mathbb P}(n^{-1/2})$.

**Control of faster directions.** Write $s_t=\varepsilon_n\nu^t$ and consider all steps up to $s_t\le A\sqrt{r_n}$ for an arbitrary fixed $A>0$. This interval has length $O(\log n)$. The affine iterate $\eta\sum_{j<t} M^j\hat v$ restricted to the selected space equals $(\nu^t-1)Q\hat v/\mu$. On slower directions the norm is at most a constant times $t\omega^t\varepsilon_n$ on the same high probability event, for some fixed $1\le\omega<\nu$. On faster directions, when present, it is bounded by a constant times $\varepsilon_n^2\rho^t\le s_t^2$. Hence the affine iterate has norm at most a constant times $s_t$.

Suppose inductively that the displacements through step $t-1$ have norm at most twice this last bound. The norm of the discrepancy from the affine iterate at $t$ is then bounded by a constant times

$$\sum_{j<t}\rho^{t-1-j}(n^{-1/2}s_j+s_j^2).$$

The sum with $s_j^2$ is at most $s_t^2/(\nu^2-\rho)$. If $\nu<\rho$ then $n^{-1/2}=\varepsilon_n\le s_j$, so this bound handles both terms. If $\nu=\rho$, the other sum is $t n^{-1/2}s_t/\nu$. The total is uniformly $o(s_t)$ on this interval, closing the induction including containment in the ball. Thus for steps tending to infinity in that interval,

$$u_t=\nu^t Q\hat v/\mu+o_{\mathbb P}(s_t).$$

The bounds hold uniformly from any diverging lower cutoff.

**Passing the level.** Let $t_0$ solve $\varepsilon_n\nu^{t_0}=\sqrt{r_n}$ in real time. It tends to infinity. In any fixed window around $t_0$, Taylor expansion of the population risk at the changed start now gives

$$\Delta_t=\nu^{2t}\lVert Q\hat v\rVert^2/(2\mu)+o_{\mathbb P}(r_n).$$

The population linear term is $O_{\mathbb P}(\sqrt{r_n/n})=o_{\mathbb P}(r_n)$, the Hessian differs from $J$ by $O_{\mathbb P}(n^{-1/2})$ and the cubic remainder is $O_{\mathbb P}(r_n^{3/2})$.

The crossing is in a sufficiently wide fixed window with arbitrarily high probability. Indeed before the window the uniform upper bound on $|\Delta_t|$ is a constant times $n^{-1/2}s_t+s_t^2$, which can be made smaller than $r_n$ by moving the left endpoint back a fixed number of steps. At the right endpoint the leading term exceeds $2r_n$ with arbitrarily high probability by positivity of the limiting scaled norm. Here one can choose $A$ large enough to include that endpoint, since the displacement bound uses a constant independent of $A$ for all sufficiently large $n$.

The leading term is increasing and multiplying it by a factor tending to one in probability changes the unrounded forecast by $o_{\mathbb P}(1)$. As in the [[How the initial empirical gradient sets the time to a drop in population risk|unperturbed case]], the normalized projection has an atomless positive limit. The chance that the unrounded forecast lies arbitrarily close to an integer vanishes as the distance shrinks, by taking subsequences of the deterministic shift modulo one. Thus the first crossing equals the rounded prediction with probability tending to one. Replacing the projected vector as stated changes its relative norm by $o_{\mathbb P}(1)$ and has the same conclusion. ∎

> [!notation]
> - $u_t$, $M$, $e_t$ — displacement, linearized population update and remainder.
> - $C$, $A$, $s_t$, $\omega$ — local bound, window multiplier, displacement scale and growth bound on slower directions.

## Remarks

The comparison $\rho<\nu^2$ lets the square of the weaker growth dominate a faster disturbance seeded at second order. This argument leaves the equality case and the reversed inequality open.
