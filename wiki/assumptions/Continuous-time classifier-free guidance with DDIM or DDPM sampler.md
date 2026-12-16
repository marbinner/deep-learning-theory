---
type: assumption
summary: Classifier-free guidance is applied inside either the DDPM SDE or the DDIM ODE, with the guided score the linear combination of conditional and unconditional scores.
axis: algorithm
source: "[[bradley2024classifierfree]]"
locator: "Section 2.2, Eqs. (6)--(7)"
review: draft
---

Classifier-free guidance replaces the conditional score in either the continuous-time DDPM reverse SDE or the continuous-time DDIM reverse ODE by the guided score
$$\nabla_u \log q_{\tau,\gamma}(u\mid c) = (1-\gamma)\nabla_u\log q_\tau(u) + \gamma\nabla_u\log q_\tau(u\mid c),$$
with guidance strength $\gamma$, where $q_\tau(u)$ and $q_\tau(u\mid c)$ are the noised unconditional and conditional densities at diffusion time $\tau$.

```quote
CFG replaces the usual conditional score $\nabla_{x}\log p_{t}(x|c)$ in (4) or (5) at each timestep $t$ with the alternative score $\nabla_{x}\log p_{t,\gamma}(x|c)$. In SDE form, the CFG updates are

$\displaystyle\textsf{\(\textsf{CFG}_{\textsf{DDPM}}\)}:\quad dx$ $\displaystyle=-\frac{1}{2}\beta_{t}x~dt-\beta_{t}\nabla_{x}\log p_{t,\gamma}(x|c)dt+\sqrt{\beta_{t}}d\overline{w}$ (6)

$\displaystyle\textsf{\(\textsf{CFG}_{\textsf{DDIM}}\)}:\quad dx$ $\displaystyle=-\frac{1}{2}\beta_{t}x~dt-\frac{1}{2}\beta_{t}\nabla\log p_{t,\gamma}(x|c)dt,$ (7)

$\displaystyle\text{where }\nabla_{x}\log p_{t,\gamma}(x|c)$ $\displaystyle=(1-\gamma)\nabla_{x}\log p_{t}(x)+\gamma\nabla_{x}\log p_{t}(x|c).$
```

> [!notation]
> - $u$ — a state in the data space at diffusion time $\tau$.
> - $\tau$ — the diffusion time. The source writes `$t$`.
> - $q$ — a density on the data space: the noised unconditional, conditional, or guided distribution that the formula names. The source writes `$p$`.
> - $c$ — a conditioning value.
> - $\gamma$ — the classifier-free guidance strength.
