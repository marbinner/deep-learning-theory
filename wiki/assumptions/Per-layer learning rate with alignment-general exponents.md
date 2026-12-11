---
type: assumption
summary: Each layer is given its own learning rate, the exponent of each set by the alignment assumption the training recipe adopts, and the base constant is the same at every width.
axis: algorithm
source: "[[everett2024scaling]]"
locator: "Section 3.3, Table 1"
implies: ["[[Constant learning rate]]"]
review: draft
---

A network is trained with a **per-layer learning rate with alignment-general exponents** when each layer $l$ is given its own learning rate, with a base rate that does not depend on the width, a constant multiplier tuned per layer type at the base width $m_0$ and reused at every width, and an exponent taken per layer from the maximum stable learning rate of the source's alignment-general stability constraints under one of its two alignment assumptions — "full alignment" ($\alpha_l = u_l = 1$, $\omega_l = 1/2$ for every $l$) or "no alignment" ($\alpha_l = u_l = \omega_l = 1/2$ for every $l$) — the exponents $\alpha_l$, $\omega_l$ and $u_l$ being those of the alignment contributions to the activations: $\alpha_l$ for the term in which the update of layer $l$ meets the activations entering it, $\omega_l$ for the term in which the initialization of layer $l$ meets the change of those activations, and $u_l$ for the term in which the two changes meet. The prior work's assumptions are the special case $\alpha_l = 1$ for every layer of the source's numbering except the embedding layer, $\omega_l = 1/2$ for every layer below the readout, and $\omega_{L+1} = 1$ for the readout layer.

> [!notation]
> - $m_0$ — the base model width at which the constant multipliers are tuned.
> - $\alpha_l$ — the alignment exponent of the term in which the update of layer $l$ meets the activations entering it: the norm of that product scales like the width to this power times the norms of its factors.
> - $u_l$ — the alignment exponent of the term in which the update of layer $l$ meets the change of the activations entering it.
> - $\omega_l$ — the alignment exponent of the term in which the initialization of layer $l$ meets the change of the activations entering it.

```quote
In this paper, we take a broad perspective on the theory and practice of width scaling across parameterizations and optimizers. [...] Rather than making specific assumptions about alignment and then deriving which parameterizations are stable and nontrivial under those assumptions, as in Yang & Hu (2021) and Yang & Littwin (2023), we propose general stability and nontriviality constraints as a function of those alignment variables. [...] We will define $\alpha_{l},\omega_{l},$ and $u_{l}$ to be the exponents of the alignment contributions from these three terms, where the alignment exponent quantifies how the norm of the product scales compared to the norm of the factors. [...] "full alignment" where $\alpha_{l}=u_{l}=1$ and $\omega_{l}=1/2$ and "no alignment" where $\alpha_{l}=u_{l}=\omega_{l}=1/2$.
```

## Remarks

- The alignment exponents are one for a product whose norm scales like the norm of the factors times the width (full alignment), and one half for one whose norm scales like the norm of the factors times the square root of the width (no alignment). A third family of choices, $\alpha_l = u_l$ between one half and one, is left to future work (Section 3.3.4).
- The source's model is an MLP with $L$ hidden layers, input and output dimensionality $d$, hidden dimensionality $n$, and weight matrices $W_1$ (embedding), $W_2, \dots, W_L$ (hidden) and $W_{L+1}$ (readout); it counts the layers as $l = 1, \dots, L+1$. This note writes the layers $l = 1, \dots, L$ as the notation of the whole wiki does, so the source's readout layer $L+1$ is layer $L$ here; the exponents $\alpha_l$, $u_l$, $\omega_l$ keep the source's layer numbering.
- The prior work's assumption that the initialization of the readout layer is fully aligned with the change of the activations entering it, $\omega_{L+1} = 1$, is what excludes the standard and neural tangent parametrizations from feature learning under any learning rate prescription; the alignment-general space sets $\omega_{L+1} = 1/2$ instead, and under either of its two assumptions all four parameterizations have per-layer learning rates in the feature learning limit (Section 3.3.3).
- The assumption restricts the algorithm of the run: it says how the learning rates are chosen, not that any one rate is optimal. The maximum stable learning rate it derives is the largest the source allows under its alignment assumption.
- The exponents of the source's Table 1 are in terms of the parameterization of each layer (its multiplier exponent and initialization exponent) and the optimizer family (SGD, Adam, Adafactor), and the source recovers the prior work's stability constraints as the special case above.