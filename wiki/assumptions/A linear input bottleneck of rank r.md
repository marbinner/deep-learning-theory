---
type: assumption
summary: The noisy input reaches the predictor only through a deterministic rank-r linear encoder A of rank r < d, after which any measurable decoder may be applied.
axis: architecture
source: "[[kang2026noise]]"
locator: "Section 3.1, Eq. (4)"
review: draft
---

Write the noisy input as $Y_t = X_1 + \sigma_t \varepsilon$, with $X_1 \in \mathbb{R}^d$ and standard Gaussian noise $\varepsilon$. The architecture observes the input only through a deterministic linear encoder $A \in \mathbb{R}^{r \times d}$ of rank $r < d$,

$$Y_t \longmapsto AY_t \longmapsto g(AY_t),$$

where the decoder $g$ ranges over all measurable maps from $\mathbb{R}^r$ to $\mathbb{R}^d$ with finite squared risk. All computation after the encoder, including attention and output layers, is unrestricted and lies inside $g$.

> [!notation]
> - $Y_t$ — the noisy observation $X_1 + \sigma_t \varepsilon$.
> - $X_1$ — the clean data vector.
> - $\varepsilon$ — the noise variable.
> - $A$ — the deterministic linear encoder.
> - $r$ — the rank of the encoder, with $r < d$.
> - $g$ — the unrestricted measurable decoder acting on the encoded input.

```quote
where $A\in\mathbb{R}^{r\times d}$ is a deterministic linear encoder of rank $r<d$, shared across $t$, and $\mathcal{F}$ is the class of all measurable decoders from $\mathbb{R}^{r}$ to $\mathbb{R}^{d}$ with finite squared risk.
```

## Remarks

- The assumption applies in particular when a model width is below the patch dimension, or when a patch embedding passes through an intermediate layer narrower than the patch (Section 2 and Section 3.1).
- The encoder is deterministic and shared across noise levels; the source's Theorem 1 and Corollary 2 use this condition together with a finite second moment for the clean data.
