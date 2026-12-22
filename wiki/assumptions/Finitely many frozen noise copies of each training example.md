---
type: assumption
axis: objective
summary: The denoising loss is computed on a fixed number of noised copies of each clean training example, whose noises are drawn once before training and never again.
source: "[[urfin2026first]]"
locator: "Section 1, Eq. (2)"
review: draft
---

At one fixed diffusion time $\tau$, each clean training example $x_i$ gets $M$ independent standard Gaussian noises $\xi_{i 1}, \dots, \xi_{i M}$, drawn once and kept throughout training. The score model $s$ is trained on the $n M$ noised inputs $\tilde x_{i k} = \mathrm{e}^{-\tau} x_i + \sqrt{\Delta_\tau}\, \xi_{i k}$ with $\Delta_\tau = 1 - \mathrm{e}^{-2\tau}$, by minimizing

$$\mathcal{L}(s) = \frac{1}{2 d n M} \sum_{i=1}^n \sum_{k=1}^M \Bigl\lVert s(\tilde x_{i k}) + \frac{\xi_{i k}}{\sqrt{\Delta_\tau}} \Bigr\rVert^2 .$$

```quote
We attach to each sample $\bm{\mathrm{x}}^{\nu}$ a set of $m$ noise realizations $\{\bm{\xi}^{\nu\alpha}\}_{\alpha=1,\ldots,m}$, drawn once and then fixed throughout training, and consider the empirical loss
```

> [!notation]
> - $M$ — the number of frozen noise copies of each clean example.
> - $\xi_{i k}$ — the noise of the $k$-th copy of the training example $x_i$, a standard Gaussian vector.
> - $\tilde x_{i k}$ — the $k$-th noised copy of the training example $x_i$.
> - $\Delta_\tau$ — the variance of the noise in a noised input at diffusion time $\tau$.
> - $\tau$ — the diffusion time, which fixes the noise level. It is not the training time $t$.
> - $s$ — the score model at the fixed diffusion time, a map from $\mathbb{R}^d$ to $\mathbb{R}^d$.

## Remarks

- With $M = 1$ this is a regression with one independent noise for each example. With $M \to \infty$ the inner average becomes the expectation over the noise, which is the usual [[denoising score matching]] loss on a fixed training set. At a finite $M$ the condition is a different one, since the noise can be fitted along with the images.
- In practice the noise is drawn anew at every step while the clean images are reused. The source calls this training online in the noise and offline in the clean data, and says that its results reach it in the limit of large $M$.
- The source writes the number of copies `m`, the diffusion time `t` and the training time `τ`. This wiki keeps $m$ for a width and $t$ for the training time.
