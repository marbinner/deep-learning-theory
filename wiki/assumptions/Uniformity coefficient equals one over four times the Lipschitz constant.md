---
type: assumption
summary: "The uniformity coefficient of the U-MAE loss is set to one over four times the bi-Lipschitz constant of the decoder."
axis: objective
source: "[[zhang2022how]]"
locator: "Section 4.1"
review: draft
---

In the [[Uniformity-enhanced masked autoencoder loss|uniformity-enhanced masked autoencoder loss]], the coefficient of the uniformity penalty is set to

$$\lambda_{\mathrm{unif}} = \frac{1}{4\kappa_L},$$

where $\kappa_L$ is the bi-Lipschitz constant of the decoder in [[Decoder is bi-Lipschitz]]. The source writes the coefficient as $\lambda$ and the Lipschitz constant as $L$.

```quote
Arora et al. [25] empirically show that the mean classifier can obtain comparable performance to learnable linear heads. By default, we set the uniformity coefficient $\lambda=1/(4L)$ as in Theorem 13.
```

> [!notation]
> - $\lambda_{\mathrm{unif}}$ — the coefficient of the uniformity penalty; the source writes `\lambda`.
> - $\kappa_L$ — the bi-Lipschitz constant of the decoder; the source writes `L`.

## Remarks

- This is the value for which Theorem 3.7 of [[zhang2022how]] lower-bounds the U-MAE loss by a multiple of the spectral contrastive loss, which is then used in the downstream classification bound of Theorem 4.1.
