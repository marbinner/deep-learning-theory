---
type: definition
kind: object
family: loss
axis: objective
summary: The objective that trains a denoiser to output the conditional mean of a clean image given a Gaussian-corrupted copy, from which the score of the noisy distribution is recovered.
source: "[[kadkhodaie2024generalization]]"
locator: "Section 2.1, Eq. (4)"
review: draft
---

**Denoising score matching** trains a denoiser $f_\theta(z)$ to minimize the mean squared error between a clean image $x$ and its reconstruction from a copy $z$ corrupted by Gaussian noise of standard deviation $\sigma$:

$$\mathbb{E}_{x,z} \left\lVert x - f_\theta(z) \right\rVert^2,$$

where $z = x + \sigma \varepsilon$ and $\varepsilon$ is standard Gaussian. At the minimizer the denoiser is the conditional mean, $f_\theta(z) = \mathbb{E}[x \mid z]$, and the score model is recovered from it as

$$s_\theta(z) = \frac{f_\theta(z) - z}{\sigma^2}.$$

```quote
The score is learned by training a denoiser $f_{\theta}(y)$ to minimize the mean squared error (MSE) (Raphan & Simoncelli, 2011; Vincent, 2011): [...] so that $f_{\theta}(y)\approx\mathop{\mathbb{E}}_{x}\mathopen{}\mathclose{{\left[{x\,|\,y}}}\right]$. This estimated conditional mean is used to recover the estimated score using eq. 3: $s_{\theta}(y)=(f_{\theta}(y)-y)/\sigma^{2}$.
```

> [!notation]
> - $z$ — a noise-corrupted image.
> - $\varepsilon$ — a standard Gaussian random vector of the same shape as the image.
> - $s_\theta(z)$ — the score model, the estimate of the gradient of the log-density of $z$.

## Remarks

- The source writes `y` for the noisy image; this note writes $z$, because $y$ is a label in the wiki's notation.
- The objective is the mean squared error at a fixed noise level, averaged over the noise levels used in training. The source trains universal denoisers that take no noise level as input, and the score is recovered at each level by the formula above.
- The formula above is the case in which the forward process does not scale the clean image. The source of [[The optimal denoising score reproduces the training set]] writes the general case, with a scaling of the clean image and a noise standard deviation at each level.
- The minimizer is a statement about the function class. A network trained by gradient descent need not reach it.
