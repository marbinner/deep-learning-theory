---
type: result
summary: "For a one-dimensional objective and symmetric stable noise with tail index below two, the process rescaled in time by a negative power of the noise level becomes a Markov chain on the minima whose rates are set by valley widths."
rigor: proved
kind: theorem
provenance: published
source: "[[simsekli2019tail]]"
locator: "Section 2, Theorem 2, recalled from Pavlyukevich [42], where it is proved"
assumes: ["[[The objective is one-dimensional with non-degenerate extrema and growing gradient]]", "[[Gradient noise is a symmetric stable vector]]", "[[Small constant learning rate]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Escape rate from a basin]]"]
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let the objective satisfy [[The objective is one-dimensional with non-degenerate extrema and growing gradient|the one-dimensional growth and non-degeneracy conditions]], and let the gradient noise be [[Gradient noise is a symmetric stable vector|symmetric stable]] with tail index $\alpha\in(0,2)$. Consider the continuous-time limit of SGD
$$\mathrm{d}\theta_t^\varepsilon=-\mathcal{L}'(\theta_t^\varepsilon)\,\mathrm{d}t+\varepsilon\,\mathrm{d}\Lambda_t^\alpha,$$
where $\Lambda_t^\alpha$ is an $\alpha$-stable Lévy process and $\varepsilon>0$ is the noise scale. Let $\theta_i^\star$ be the local minima and $\theta_i^{\mathrm{b}}$ the local maxima between them; for $r$ minima, set the boundary values $\theta_0^{\mathrm{b}}=-\infty$ and $\theta_r^{\mathrm{b}}=+\infty$, so that the reciprocal powers involving these boundary maxima vanish. Let $Q=(q_{ij})$ be the generator on the minima defined by the transition rates
$$q_{ij}=\frac{1}{\alpha}\left|\frac{1}{|\theta_{j-1}^{\mathrm{b}}-\theta_i^\star|^{\alpha}}-\frac{1}{|\theta_j^{\mathrm{b}}-\theta_i^\star|^{\alpha}}\right|,\qquad q_{ii}=-\sum_{j\neq i}q_{ij}.$$
Then as $\varepsilon\to0$, for an initial point in the basin of a minimum, the rescaled process $\theta_{t\varepsilon^{-\alpha}}^\varepsilon$ converges in the sense of finite-dimensional distributions to a continuous-time Markov chain on the local minima with generator $Q$. Consequently the time to move between minima scales as $\varepsilon^{-\alpha}$, and the invariant density of the chain is set by the widths of the valleys. The theorem is recalled in [[simsekli2019tail]] from Pavlyukevich [42], where it is proved; the source paper does not prove it.

```quote
#### Theorem 2 ( [ 42 ] ) .

Let $w_{0}\in S_{i}$, for some $1\leq i\leq r$. For $t\geq 0$,
$w_{t\varepsilon^{-\alpha}}^{\varepsilon}\to Y_{m_{i}}(t)$, as $\varepsilon\to 0$,
in the sense of finite-dimensional distributions, where $Y=(Y_{y}(t))_{t\geq 0}$ is a continuous-time Markov chain on a state space $\{m_{1},m_{2},\dots,m_{r}\}$ with the infinitesimal generator $Q=(q_{ij})_{i,j=1}^{r}$ with

$\displaystyle q_{ij}$
$\displaystyle=$
$\displaystyle\frac{1}{\alpha}\left|\frac{1}{|s_{j-1}-m_{i}|^{\alpha}}-\frac{1}{|s_{j}-m_{i}|^{\alpha}}\right|,$

(13)

$\displaystyle q_{ii}$
$\displaystyle=$
$\displaystyle-\sum\nolimits_{j\neq i}q_{ij}.$

(14)

This process admits a density $\pi$ satisfying $Q^{T}\pi=0$.
```

> [!notation]
> - $\varepsilon$ — the noise scale of the Lévy-driven diffusion.
> - $\Lambda_t^\alpha$ — the one-dimensional $\alpha$-stable Lévy process driving the diffusion.
> - $q_{ij}$ — the transition rate from minimum $i$ to minimum $j$ of the rescaled limit.
> - $Q$ — the generator matrix with entries $q_{ij}$.
> - $r$ — the number of local minima of the one-dimensional objective.

## Proof

Theorem 2 is proved in Pavlyukevich [42] and recalled in [[simsekli2019tail]], which gives no proof of it. The recalled result is stated for the one-dimensional Lévy-driven SDE, which is the continuous-time limit of SGD under the stable-noise assumption (Section 2). The process after the time change $t\mapsto t\varepsilon^{-\alpha}$ has a well-defined limit on the local minima because the jumps of the Lévy process can cross a barrier without the process climbing over the maximum.

## Remarks

- [[simsekli2019tail]] recalls Theorem 2 from Pavlyukevich [42] and does not prove it; the proof is in Pavlyukevich [42] (Section 2 and reference [42]).
- The source notes that for Brownian motion instead of a stable Lévy process, the transition times remain exponentially distributed but the scaling $\varepsilon^{-\alpha}$ is replaced by an exponential in the barrier depth divided by $\varepsilon^2$; this is the reason the two noise shapes favor different minima (Section 2, after Theorem 1).
- The theorem is stated for the continuous-time SDE, not for the discrete SGD iteration. The source lists the discrete process as an open problem and its measurements of the tail index as the empirical bridge (Section 5).
- The exponent $\alpha$ is the same tail index that defines the jump law of $\Lambda_t^\alpha$; for $\alpha=2$ the stable law is Gaussian and the Brownian scaling applies.
