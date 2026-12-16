---
type: assumption
summary: "The encoder, decoder and prior families are rich enough that the rate-distortion curve has a region of fixed slope, as in the infinite model family."
axis: architecture
source: "[[alemi2018fixing]]"
locator: "Section 2"
review: draft
---

The encoder, decoder and prior families are rich enough that their rate-distortion curve contains a region of fixed slope, as in the source's infinite model family, so that multiple combinations of rate and distortion achieve the same value of the beta-weighted objective.

```quote
Notice however that if our model family was rich enough to have a region of its $RD$-curve with some fixed slope (e.g. in the extreme case, the $\beta=1$ line in the infinite model family limit), the $\beta$-VAE objective cannot uniquely target any of those equivalently sloped points. In these cases, fully exploring the frontier would require a different constraint.
```

## Remarks

This is the richness condition of the source's rate-distortion view, not a restriction on architecture depth or width. For a finite model family the source says the location of the slope-one point depends on the architecture and the relative powers of encoder, decoder and marginal (Section 2).
