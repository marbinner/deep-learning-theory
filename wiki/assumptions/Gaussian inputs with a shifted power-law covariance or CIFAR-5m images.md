---
type: assumption
summary: The inputs are Gaussian in dimension 200 with variances that fall as the power 1.7 of a shifted index, or they are the images of CIFAR-5m in their principal components.
axis: data
source: "[[karkada2026predicting]]"
locator: "Section 6 and Appendix G"
review: draft
---

The inputs of a run come from one of two distributions. The first is a centred Gaussian in dimension $d = 200$ whose covariance is diagonal with variances $\gamma_i = (i + 6)^{-1.7}$. The second is the image data set CIFAR-5m, more than five million images drawn from a generative model trained on [[CIFAR-10]].

```quote
We train MLPs online on multi-Hermite polynomial target functions of Gaussian data and CIFAR-5m
```

> [!notation]
> - $\gamma_i$ — the variance of the inputs along the $i$-th coordinate direction.

## Remarks

- The shift by 6 makes the first few variances nearly equal: $\gamma_1$ is about 1.25 times $\gamma_2$, where an unshifted law would give 3.2.
- One variation of the experiment uses the exponent 1.14 in place of 1.7 (Appendix G, Fig. 20).
- The source does not state how the images were scaled or whitened before they entered the network.
