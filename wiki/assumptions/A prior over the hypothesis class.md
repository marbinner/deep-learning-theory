---
type: assumption
summary: A prior distribution over the hypotheses of the class is fixed before the training sample is drawn.
axis: initialization
source: "[[buzu2024uniform]]"
locator: "Section 3, Eq. (3)"
review: draft
---

A probability distribution $\mathcal{P}$ over the hypotheses of the class is fixed before the training sample is seen.

```quote
where $\mathcal{P}(h)$ is some prior over the hypotheses class.
```

> [!notation]
> - $\mathcal{P}$ — the prior over the hypotheses of the class.

## Remarks

- Conditioning this prior on zero training error gives the posterior over interpolating hypotheses that the source studies (Section 3, Eq. (3)).
- For neural networks the prior is induced by a distribution over parameters; the source's main quantitative bounds use a uniform prior over quantized parameters (Section 4).
