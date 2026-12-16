---
type: definition
kind: object
aliases: [U-MAE loss]
summary: "The masked autoencoder loss plus a weighted squared similarity of representations of independent visible views, which discourages dimensional collapse."
axis: objective
source: "[[zhang2022how]]"
locator: "Section 3.4, Eqs. (10)-(11)"
review: draft
---

The **uniformity-enhanced masked autoencoder loss** adds to the [[Masked autoencoder|masked autoencoder]] reconstruction loss a uniformity penalty on the representations of independent visible views:

$$\mathcal{L}_{\mathrm{U\text{-}MAE}}(h) = \mathcal{L}_{\mathrm{MAE}}(h) + \lambda_{\mathrm{unif}}\,\mathcal{L}_{\mathrm{unif}}(E), \qquad \mathcal{L}_{\mathrm{unif}}(E) = \mathbb{E}_{x_1}\,\mathbb{E}_{x_1^-}\left(E(x_1)^\top E(x_1^-)\right)^2,$$

where $x_1^-$ is an independently drawn visible view and $\lambda_{\mathrm{unif}} > 0$ is the uniformity coefficient. The source writes the coefficient as $\lambda$.

```quote
To further enhance the feature diversity of MAE, inspired by the uniformity loss in contrastive learning [22, 4, 13], we propose the following Uniformity-enhanced MAE (U-MAE) loss with an explicit regularization on feature uniformity through a coefficient $\lambda>0$,

$\displaystyle{\mathcal{L}}_{\text{U-MAE}}(h)$
$\displaystyle={\mathcal{L}}_{\text{MAE}}(h)+\lambda\cdot{\mathcal{L}}_{\text{unif}}(f),$

(10)

$\displaystyle\text{where }{\mathcal{L}}_{\text{unif}}(f)$
$\displaystyle=\mathbb{E}_{x_{1}}\mathbb{E}_{x^{-}_{1}}(f(x_{1})^{\top}f(x_{1}^{-}))^{2},$

(11)

and ${x}^{-}_{1}$ denotes an independently drawn unmasked view from ${\mathcal{X}}_{1}$.
```

> [!notation]
> - $\mathcal{L}_{\mathrm{U\text{-}MAE}}$ — the uniformity-enhanced masked autoencoder loss.
> - $E$ — the encoder mapping a visible view to a latent representation; the source writes `f`.
> - $h$ — the autoencoder $D\circ E$.
> - $\lambda_{\mathrm{unif}}$ — the coefficient of the uniformity penalty; the source writes `\lambda`.
> - $x_1^-$ — an independently drawn visible view.
> - $\mathcal{L}_{\mathrm{unif}}$ — the uniformity penalty: the expected squared inner product of the representations of two independent visible views.

## Remarks

- The source shows that under a bi-Lipschitz decoder and a suitable choice of the coefficient, this loss is lower bounded by the spectral contrastive loss of the encoder (Theorem 3.7 of [[zhang2022how]]).
- The penalty is the same spectral uniformity term used in spectral contrastive learning; it encourages the representations of unrelated views to have small inner product.
