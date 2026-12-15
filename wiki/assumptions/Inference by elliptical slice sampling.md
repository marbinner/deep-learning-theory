---
type: assumption
summary: The posterior over the latent function of the Gaussian process classifier is sampled by elliptical slice sampling rather than integrated exactly.
axis: algorithm
source: "[[adlam2020cold]]"
locator: "Section 2"
review: draft
---

The posterior over the latent function values of the Gaussian process classification model is approximated by samples from elliptical slice sampling, because the posterior of the Gaussian process classifier is intractable.

```quote
We use a “critically initialized” NNGP with two hidden layers. Since the posterior of GP classification is intractable (Williams & Rasmussen, 2006), we perform inference using elliptical slice sampling (Murray et al., 2010) to marginalize over the latent space.
```

## Remarks

- The source uses elliptical slice sampling to marginalize over the latent function space; it is not exact posterior inference, unlike the closed-form Gaussian process regression posterior studied in the same paper.
