---
type: assumption
summary: "The inverse temperature of the self-attention is zero, so the attention weights are uniform and each token moves towards the mean of all tokens."
axis: architecture
implies: ["[[Small inverse temperature]]"]
source: "[[geshkovski2025mathematical]]"
locator: "Section 4.1"
review: draft
---

The inverse temperature of the self-attention is $\beta = 0$. The attention weights are then all $1/N$, and the [[self-attention flow of tokens on the sphere]] reads

$$\dot{x}_i(t) = \mathsf{P}^{\perp}_{x_i(t)}\left( \frac{1}{N} \sum_{j=1}^{N} x_j(t) \right),$$

which is the same for the normalized and the unnormalized flow. The condition removes the similarity information from the coupling: every token is pulled towards the mean of all tokens, with the same weight.

```quote
In this section and in Section 5, we begin by focusing on extreme choices of $\beta$ whilst $d,n$ are fixed. We first focus on the case $\beta=0$ (Section 4.1), before moving to the case $\beta\ll 1$ by a perturbation argument (Section 4.2).
```

## Remarks

- The condition is on the architecture, the inverse temperature of the attention layer, and not on the data or on the run: at $\beta = 0$ the layer still has the same form.
- It is the extreme case of [[Small inverse temperature]], and the source proves its results at $\beta = 0$ first and extends them to small $\beta$ by a perturbation argument.
