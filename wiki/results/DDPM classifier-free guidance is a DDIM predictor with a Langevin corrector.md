---
type: result
summary: In the SDE limit, DDPM classifier-free guidance equals a DDIM predictor step followed by a Langevin corrector step for a gamma-powered distribution with guidance scale twice gamma minus one.
rigor: proved
kind: theorem
provenance: published
source: "[[bradley2024classifierfree]]"
locator: "Theorem 3"
assumes: ["[[Continuous-time classifier-free guidance with DDIM or DDPM sampler]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

In the continuous-time limit, the differential of the DDPM variant of [[Continuous-time classifier-free guidance with DDIM or DDPM sampler|classifier-free guidance]] with strength $\gamma$ equals the sum of the DDIM predictor differential and a Langevin corrector differential for the gamma-powered distribution at strength $2\gamma-1$:

$$\Delta_{\text{DDPM}}(u,\tau,\gamma)=\Delta_{\text{DDIM}}(u,\tau)+\Delta_{\text{LD}}(u,\tau,2\gamma-1).$$

```quote
In the SDE limit, CFG
is equivalent to a predictor-corrector. That is, the following differentials are equal:

$\displaystyle\Delta\textsf{CFG}_{\textsf{DDPM}}(x,t,\gamma)$
$\displaystyle=\Delta\textsf{DDIM}(x,t)+\Delta\textsf{LD}_{\textsf{G}}(x,t,2\gamma-1)=:\Delta\textsf{PCG}_{\textsf{DDIM}}(x,t,2\gamma-1)$

(17)

Notably, the guidance scales of CFG
and the above Langevin dynamics are not identical.
```

> [!notation]
> - $\Delta$ — the differential increment of one sampling step: $\Delta_{\text{DDPM}}$ for DDPM guidance, $\Delta_{\text{DDIM}}$ for the DDIM probability-flow ODE, and $\Delta_{\text{LD}}$ for the Langevin corrector step.
> - $u$ — the state of the diffusion process at diffusion time $\tau$. The source writes `$x$`.
> - $\tau$ — the diffusion time. The source writes `$t$`.
> - $\gamma$ — the classifier-free guidance strength.

## Proof

The source proves Theorem 3 by direct algebra in Section 4.2, comparing the coefficients of the guided SDE and the predictor-corrector differentials.

## Remarks

The source notes that the guidance strength of the corrector is not the same as the classifier-free guidance strength: it is $2\gamma-1$. The characterization is proved for the stochastic DDPM form; the source lists the deterministic DDIM form as an open question in Section 5.2.

