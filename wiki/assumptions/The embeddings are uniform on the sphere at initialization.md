---
type: assumption
summary: The rows of the two modalities' embedding matrices are drawn independently and uniformly from the unit sphere at initialization.
axis: initialization
source: "[[yaras2026explaining]]"
locator: "Theorem 3.3"
review: draft
---

The rows of the embedding matrices $E_{\mathrm{X}}(0)$ and $E_{\mathrm{Y}}(0)$ of the two modalities are drawn independently and uniformly from the unit sphere $\mathbb{S}^{d-1}$ at initialization.

> [!notation]
> - $E_{\mathrm{X}}(0)$, $E_{\mathrm{Y}}(0)$ — the embedding matrices of the two modalities at initialization, with $E_{\mathrm{X}}$, $E_{\mathrm{Y}}$ the $\ell_2$-normalized embedding matrices of the two modalities.

```quote
Suppose the rows of ${\bm{H}}_{X}(0),{\bm{H}}_{Y}(0)$ are drawn independently and uniformly from $\mathbb{S}^{d-1}$.
```

## Remarks

- The source says this aligns with practice: the final-layer linear projections of the two encoders are typically initialized from a zero-mean isotropic Gaussian distribution, and the normalized features of a Gaussian vector are uniformly spread over the sphere (Section 3.2).
- This is the initialization at which [[At initialization, mismatched pairs enlarge the modality gap of a contrastive model]] states its growth of the modality gap.