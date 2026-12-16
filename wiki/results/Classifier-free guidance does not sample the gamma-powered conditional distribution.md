---
type: result
summary: There is a joint distribution of data and conditioning for which neither the DDIM nor the DDPM variant of classifier-free guidance samples the gamma-powered conditional distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[bradley2024classifierfree]]"
locator: "Theorem 2"
assumes: ["[[Continuous-time classifier-free guidance with DDIM or DDPM sampler]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

There exist a joint distribution $q(x,c)$ over data $x$ and conditioning $c$ and a guidance strength $\gamma>0$ such that neither the DDIM variant nor the DDPM variant of [[Continuous-time classifier-free guidance with DDIM or DDPM sampler|classifier-free guidance]] samples the gamma-powered conditional distribution

$$q_{0,\gamma}(x\mid c)\propto q_0(x)^{1-\gamma}q_0(x\mid c)^\gamma.$$

```quote
There exists a joint distribution $p(x,c)$ and a $\gamma>0$ such that neither $\textsf{CFG}_{\textsf{DDIM}}$
nor $\textsf{CFG}_{\textsf{DDPM}}$ produces the gamma-powered distribution $p_{0,\gamma}(x|c)\propto p_{0}(x)^{1-\gamma}p_{0}(x|c)^{\gamma}$.
```

> [!notation]
> - $q$ — a probability density of the data, unconditional, conditional, or gamma-powered. The source writes `$p$`.
> - $c$ — the conditioning variable of the counterexample.
> - $\gamma$ — the classifier-free guidance strength.

## Proof

The source proves the statement in Section 3 with explicit one-dimensional Gaussian counterexamples; the theorem is stated informally there and proved through those constructions.

## Remarks

The theorem is a negative result about the common shortcut that treats guided sampling as sampling from the gamma-powered conditional distribution. It gives no formula for the actual guided distribution, and its counterexamples have unimodal conditional distributions rather than several modes within a single conditioning class. The source's predictor-corrector characterization is [[DDPM classifier-free guidance is a DDIM predictor with a Langevin corrector]].

