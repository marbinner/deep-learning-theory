---
type: assumption
summary: The inputs are a fixed set of distinct training points with Gaussian noise added, and the standard deviation of the noise is far smaller than the smallest distance between two of the points.
axis: [data, regime]
source: "[[favero2025bigger]]"
locator: "Section 4; Appendix G, Eqs. (10) and (26)"
review: draft
---

The training points $x_1, \dots, x_n \in \mathbb{R}^d$ are distinct and fixed. The noised inputs are drawn from the training set with Gaussian noise added, that is, from the mixture

$$\hat{\mathcal{D}}_\sigma = \frac{1}{n} \sum_{i=1}^{n} \mathcal{N}(x_i, \sigma^2 I_d) ,$$

and the standard deviation $\sigma$ of the noise is far smaller than the smallest distance between two training points. The components of the mixture then hardly overlap.

> [!notation]
> - $\hat{\mathcal{D}}_\sigma$ — the distribution of the noised inputs: a training point drawn at random, with Gaussian noise of standard deviation $\sigma$ added.

```quote
Let $\Delta:=\min_{i\neq j}\|x_{i}-x_{j}\|$ be the minimum distance between training points, and assume the low-noise separated regime $$\sigma\ll\Delta.$$
```

## Remarks

- This is the end of the reverse process, where the source places memorization: there the score of the noised training set points to the nearest training point and differs most from the score of the noised data distribution (Section 4).
- The condition compares the noise with the training set. At a fixed noise level it fails once the training set is so large that two of its points are as close as the noise.
