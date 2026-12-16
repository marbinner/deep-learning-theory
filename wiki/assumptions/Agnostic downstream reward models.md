---
type: assumption
summary: "Downstream rewards are drawn from one of three agnostic finite-space models: Gaussian white noise, random goal-reaching, or scattered random sparse rewards."
axis: target
source: "[[ollivier2025which]]"
uses: ["[[Discounted Markov decision process]]"]
locator: "Section 3"
review: draft
---

The analysis considers one of three **agnostic downstream reward models** on the finite state-action pairs, all built from the stationary state-action distribution $\nu$ of the reference policy $g_0$:

- **Gaussian rewards:** the reward vector has density proportional to $\exp(-\lVert r\rVert_{L^2(\nu)}^2/2)$ over state-action pairs, with variance one.
- **Goal-reaching rewards:** sample a target pair $(s^\star,a^\star)\sim\nu$ and set $r(s,a)=\nu(s^\star,a^\star)^{-1}\mathbf{1}_{(s,a)=(s^\star,a^\star)}$.
- **Scattered random rewards:** sample points from a Poisson process of intensity $\kappa\nu$ with $\kappa>0$, attach independent weights $w_i$ of mean $\mu$ and variance $\sigma^2$ drawn from a fixed distribution, and set $r(s,a)=\sum_{i=1}^N w_i\nu(s_i,a_i)^{-1}\mathbf{1}_{(s,a)=(s_i,a_i)}$.

```quote
We will compute the average performance of successor features for three
families of rewards: random Gaussian rewards (with a white noise
continuous limit), random goal-reaching (Dirac
rewards), and “scattered random rewards”. We define each of those in
turn.
```

> [!notation]
> - $g_0$ — the reference policy.
> - $\nu$ — the stationary distribution of state-action pairs under the reference policy $g_0$.
> - $(s^\star,a^\star)$ — the randomly drawn goal state-action pair.
> - $\kappa$ — the intensity of the Poisson process in the scattered reward model.
> - $\mu,\sigma^2$ — the mean and variance of the random sparse reward weights.
> - $c_i$ — the magnitude placed at the $i$-th scattered random reward point.
> - $N$ — the number of scattered reward points.

## Remarks

- The source writes the stationary state-action distribution as `\rho` and the reference policy as `\pi_0`; this note writes $\nu$ and $g_0$, because `\rho` is a measure used in the forward-backward representation and `\pi` is the circle constant.
- All three models are defined to have continuous-space limits, and the source works in the finite case. The goal-reaching and scattered models scale by the reciprocal of the stationary probability so that their integrals against $\nu$ remain nonzero in that limit.
