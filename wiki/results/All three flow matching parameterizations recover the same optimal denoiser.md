---
type: result
summary: For the linear interpolation between noise and clean data, the x1-, velocity and x0-prediction flow-matching parameterizations recover the same optimal denoiser in the infinite-capacity limit.
rigor: proved
kind: proposition
provenance: published
source: "[[martin2026beyond]]"
locator: "Section 1, Eqs. (3)-(4), and Appendix A.1"
about: ["[[Flow matching]]", "[[Diffusion models]]"]
assumes: ["[[Linear interpolation between data and noise]]", "[[Squared loss]]"]
independent-of: [initialization]
architectures: ["[[Diffusion models]]"]
review: draft
---

For the linear path $X_t = (1-t)X_0 + tX_1$ between independent source noise $X_0$ and clean data $X_1$, let $N_\theta^\rho(x,t)$ be the raw network output for parameterization $\rho \in \{x_1, v, x_0\}$. The induced denoisers are

$$D_\theta^{x_1}(x,t) = N_\theta^{x_1}(x,t), \qquad D_\theta^v(x,t) = x + (1-t)N_\theta^v(x,t), \qquad D_\theta^{x_0}(x,t) = \frac{x-(1-t)N_\theta^{x_0}(x,t)}{t}.$$

In the infinite-capacity limit all three recover the same optimal denoiser $D^\star(x,t) = \mathbb{E}[X_1\mid X_t=x]$. When all three are trained against the same clean-data target with the denoiser loss

$$\mathcal{L}^\rho(\theta) = \mathbb{E}_{t,X_0,X_1}\left[\frac{1}{(1-t)^2}\bigl\lVert D_\theta^\rho(X_t,t)-X_1\bigr\rVert^2\right], \qquad t\sim\operatorname{Unif}([0,1]),$$

each regression reduces to a weighted squared loss on the raw network output, with weights from the source's Table 1. The same algebra covers all nine pairs of prediction space and loss space.

> [!notation]
> - $X_0$ — the source sample (noise) at interpolation time $t=0$.
> - $X_1$ — the clean data vector.
> - $N_\theta^\rho(x,t)$ — the raw network output for parameterization $\rho \in \{x_1, v, x_0\}$ at input $(x,t)$.
> - $D_\theta^\rho$ — the denoiser induced by parameterization $\rho$.
> - $D^\star$ — the optimal denoiser.
> - $\rho$ — the parameterization or prediction space.

```quote
In the infinite-capacity limit, all three recover the same optimal
denoiser
$D^{\star}(x,t):=\mathbb{E}[X_{1}\mid X_{t}=x]$. To compare them fairly, we train all models against the same target, $X_{1}$:

$$\mathcal{L}^{p}(\theta)=\mathbb{E}_{t,X_{0},X_{1}}\left[\tfrac{1}{(1-t)^{2}}\left\|D_{\theta}^{p}(X_{t},t)-X_{1}\right\|^{2}\right],\qquad t\sim\mathcal{U}([0,1]).$$

(4)
```

## Proof

The source derives the three denoisers in Eq. (3) from $X_t=(1-t)X_0+tX_1$ and checks their conditional expectations in Appendix A.1, Eqs. (18)-(21). Substituting one parameterization's algebraic conversion into the regression against another target yields weighted squared regression onto the raw output; the $3\times 3$ weights are collected in Table 1.

## Remarks

- The statement is about exact population regression with infinite representational capacity and exact optimization. The source emphasizes that in practice the parameterizations can lead to very different performances, and attributes differences to the source–data signal-to-noise ratio and to information bottlenecks.
- The source also discusses how prediction errors are amplified when converted to velocity, noting in particular that the $x_0$-prediction conversion becomes singular as $t\to 0$ (Remark 1).
