---
type: result
summary: "In simulations of the stochastic transformer with fifty tokens, at large inverse temperature the stochastic dynamics converges faster than the deterministic flow and shows no metastable plateau."
rigor: empirical
provenance: published
source: "[[fedorov2026clustering]]"
locator: "Section 6 and Appendix D.2"
assumes: ["[[Diffusion-scaled residual token update with RMS normalization]]"]
unreported: [data, target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

In numerical simulations reported by the source, with $N = 50$ tokens, inverse temperature $\beta = 4.5$, depth $L = 100$ and time horizon $T = 30$, the deterministic self-attention flow exhibits long-lived transient configurations before convergence, while the stochastic dynamics converges significantly faster and shows no metastable behavior in the sense of Geshkovski et al. (2024). At the smaller inverse temperature $\beta = 0.5$ and horizon $T = 15$, the observed convergence rates of the two dynamics are comparable. The authors state that a detailed analysis of metastability and convergence rates is beyond their scope and present this as a qualitative numerical observation.

> [!notation]
> - $T$ — the time horizon of the numerical simulation.

```quote
#### Large-$\beta$ regime (absence of metastability in the stochastic dynamics).

For larger values of $\beta$, both dynamics still converge to structured clustered configurations; however, their qualitative convergence behavior differs markedly.
The deterministic dynamics exhibits metastable behavior, characterized by long-lived transient configurations before convergence.
In contrast, no such metastability is observed numerically in the stochastic dynamics, which converges significantly faster. See Figure 9(b).

Overall, across the regimes considered here, the stochastic dynamics does not display metastable behavior in the sense of Geshkovski et al. (2024), in contrast to its deterministic counterpart at large values of $\beta$.
```

## Method

The source simulates the discrete transformer dynamics with $N = 50$ tokens, discretization depth $L = 100$, and compares the stochastic and deterministic flows at $\beta = 0.5$ with horizon $T = 15$ and at $\beta = 4.5$ with horizon $T = 30$ (Appendix D.2, Figure 9).

## Remarks

- This is a numerical comparison at fixed parameter values, not an asymptotic theorem; the source reports no error bars or trajectory counts for Figure 9 and does not state the initial distribution there.
- The deterministic flow referred to is the specialization of the hybrid deterministic dynamics with no noise and softmax attention ([[fedorov2026clustering]]).
