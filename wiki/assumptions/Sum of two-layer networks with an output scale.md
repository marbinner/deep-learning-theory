---
type: assumption
aliases: [Scaling criterion for two-layer networks]
summary: The expected inverse relative scale of a centered sum of two-layer networks is bounded by a term that vanishes with the width plus the reciprocal of the width times the output scale.
axis: regime
source: "[[chizat2019lazy]]"
locator: "Section 1.2 and Appendix A.2"
review: draft
---

Consider a [[Two-layer network with an output scale|two-layer network with an output scale]] $h_m$ with $m$ units and output scale $\alpha(m)$. Initialize the unit parameters $(\theta_i)_{i=1}^{m}$ independently and identically distributed, with $\mathbb{E}\,\varphi(\theta_i) = 0$ and with $\mathrm{J}\varphi$ not identically zero on the support of the initialization. Then for large $m$,

$$\mathbb{E}\left[\kappa_{h_m}(\theta_0)\right] \lesssim m^{-1/2} + (m\,\alpha(m))^{-1} ,$$

where $\kappa_{h_m}$ is the [[Inverse relative scale]]. As long as $m\,\alpha(m) \to \infty$ as $m \to \infty$, both terms vanish and such models are bound to reach the lazy regime; the source derives the bound in Appendix A.2 from the squared norm of the initial output by independence and centering, the concentration of the differential and the bound on the second differential.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $\kappa_h$ — the inverse relative scale of the model $h$ at its initialization.
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.
> - $\mathrm{Lip}$ — the Lipschitz constant of the function in brackets.

```quote
When initializing with independent and identically distributed variables $(\theta_{i})_{i=1}^{m}$ satisfying $\mathbb{E}\phi(\theta_{i})=0$, and under the assumption that $D\phi$ is not identically $0$ on the support of the initialization, we prove in Appendix A.2 that for large $m$ it holds

$$\mathbb{E}[\kappa_{h_{m}}(w_{0})]\lesssim m^{-\frac{1}{2}}+(m\alpha(m))^{-1}.$$

As a consequence, as long as $m\alpha(m)\to\infty$ when $m\to\infty$, such models are bound to reach the lazy regime.
```

## Remarks

- The bound is proved in Appendix A.2 of the source: the squared norm of the initial output is $m\,\alpha(m)^2\,\mathbb{E}\lVert\varphi(\theta)\rVert^2$ by independence and centering, the differential concentrates on $\mathbb{E}[\mathrm{J}\varphi(\theta)\,\mathrm{J}\varphi(\theta)^\top]$ by the law of large numbers, and the second differential is bounded by $\alpha(m)\,\mathrm{Lip}(\mathrm{J}\varphi)$.
- This is a statement about the expected value of the criterion at a random initialization, not about every initialization; the source presents it as explaining when such models "are bound to reach the lazy regime".
- The condition $\mathbb{E}\,\varphi(\theta_i) = 0$ centers the unit outputs; [[Centred initialization]] states the analogous condition deterministically as $h(\theta_0) = 0$.
- The source writes the criterion `\kappa_{h_{m}}(w_{0})` and the differential `D\phi`; this wiki writes them $\kappa_{h_m}(\theta_0)$ and $\mathrm{J}\varphi$, and reserves $m$ for the width.