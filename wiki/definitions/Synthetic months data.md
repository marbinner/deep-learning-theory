---
type: definition
kind: object
axis: data
summary: Twelve binary features arranged on a circle, generated from a noisy month angle so that nearby months co-activate more often than distant ones.
source: "[[prieto2026from]]"
locator: "Appendix A, Synthetic Months dataset"
review: draft
---

A **synthetic months dataset** has $12$ binary features, one for each calendar month. To generate a sample, choose a month, add Gaussian noise $\varepsilon$ to its angle on a circle with spacing $2\pi/12$, and let $\vartheta$ be the resulting angle; then draw each binary feature independently as a Bernoulli variable whose probability increases with its alignment to the point at angle $\vartheta$. The sharpness of that dependence is controlled by $\beta>0$, and a negative offset $\nu_0$ sets the overall sparsity. With small angular noise and large $\beta$ the code is nearly one-hot, while larger noise or smaller $\beta$ makes neighbouring months co-activate and produces a rank-two cyclic covariance.

```quote
Synthetic “Months” dataset. Each document is a 12-bit vector
$x\in\{0,1\}^{12}$ whose entries stand for the calendar months. One sample
is generated as follows. [...] Binary activations.
Draw the bits independently:
$$x_{k}\;\sim\;\text{Bernoulli}\!\bigl(\sigma(\ell_{k})\bigr),\qquad\sigma(u)=\tfrac{1}{1+e^{-u}},\qquad k=1,\dots,12.$$
With $\sigma_{\theta}{=}0$ and large $\beta$ the code is nearly one-hot; decreasing $\beta$ or increasing $\sigma_{\theta}$ mixes neighboring months, producing a rank-2 correlation structure that is analytically tractable yet retains the extreme sparsity of real bag-of-words data.
```

> [!notation]
> - $\vartheta$ — the noisy month angle on the circle.
> - $\varepsilon$ — the angular noise added to the discrete month angle.
> - $\beta$ — the sharpness of the dependence of the Bernoulli probabilities on the alignment with the month angle.
> - $\nu_0$ — the negative offset in the log-odds of the Bernoulli probabilities, which fixes the sparsity.

## Remarks

- The source writes the angle as `\theta` and the angular noise standard deviation as `\sigma_\theta`; this note writes the angle as $\vartheta$ (because $\Theta$ is the neural tangent kernel and $\theta$ is reserved for parameters in the wiki's notation) and the noise as $\varepsilon$. Its use of `\sigma` for the logistic function is avoided here; the source's logit offset `b` is $\nu_0$ here.
- The covariance of these twelve features is cyclic: adjacent months have larger second moments than months far apart. The source uses the same construction with other latent curves in Appendix H. A distribution of the twelve binary features is not determined by its second moments alone, even when the marginals and pairwise covariances are fixed; this dataset specifies the full Bernoulli law.
