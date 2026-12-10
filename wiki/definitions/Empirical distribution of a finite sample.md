---
type: definition
kind: object
axis: [data, target]
summary: The uniform mixture of point masses at the training examples, which is the distribution that a diffusion model reproduces when it memorizes its training set.
source: "[[gu2025memorization]]"
locator: "Section 1, after Eq. (2)"
review: draft
---

For a finite training sample $x_1, \dots, x_n$, the **empirical distribution** puts mass $1/n$ on each training example:

$$\hat P = \frac{1}{n} \sum_{i=1}^{n} \delta(x - x_i),$$

where $\delta$ is the Dirac point mass at zero. A draw from $\hat P$ is one of the training examples, and a model that samples from $\hat P$ reproduces its training set.

```quote
which, however, leads the reverse process towards the empirical data distribution, defined as $\widehat{\mathbf{P}}(x)=$ $\frac{1}{N}\sum_{n=1}^{N}\delta(x-x_{n})$.
```

> [!notation]
> - $\hat P$ — the empirical distribution of the training sample.
> - $\delta$ — the Dirac point mass at zero.

## Remarks

- The source writes `\widehat{\mathbf{P}}` and `N`; this note writes $\hat P$ and $n$, as the wiki does for the empirical distribution and the number of training examples.
- The empirical distribution is not the distribution the data were drawn from. It is the distribution that puts all of its mass on the sample, so it has no support outside the training examples.
- A Gaussian-smoothed version, the convolution of $\hat P$ with a Gaussian of standard deviation $\sigma$, has a density at every noise level. When the forward process scales the image, the distribution whose score the optimal denoiser estimates is the corresponding scaled and smoothed version.
