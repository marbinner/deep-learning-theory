---
type: definition
kind: property
summary: Natural data are supported on, or concentrated near, a manifold whose dimension is much smaller than the dimension of the space in which they are recorded.
source: "[[pope2021intrinsic]]"
locator: "Section 2"
axis: data
review: draft
---

The **manifold hypothesis** is the claim that the distribution of natural data, such as images, is supported on or concentrated near a manifold whose [[intrinsic dimension (definition)]] $d_{\mathrm{ID}}$ is much smaller than the dimension $d$ of the space in which the data are recorded.

```quote
While the hypothesis that natural images lie on or near a low-dimensional manifold is controversial, Goodfellow et al. (2016) argue that the low-dimensional manifold assumption is at least approximately correct for images, supported by two observations. First, natural images are locally connected, with each image surrounded by other highly similar images reachable through image transformations (e.g., contrast, brightness). Second, natural images seem to lie on a low-dimensional structure, as the probability distribution of images is highly concentrated; uniformly sampled pixels can hardly assemble a meaningful image.
```

## Remarks

- The hypothesis is a claim about the distribution of the data, not about a particular sample: a finite sample does not determine a manifold, and the intrinsic dimension is estimated from the sample with an estimator that assumes a local geometry.
- The source describes the hypothesis as controversial and reports arguments for it rather than a proof (Section 2). The estimates of the intrinsic dimension of natural image datasets, such as [[the intrinsic dimension of ImageNet is between 26 and 43]], are evidence for it, not a proof.
- The hypothesis says that the data lie on or near a manifold. The stronger condition that the inputs are drawn uniformly from a compact manifold is [[inputs uniform on a compact manifold]], under which [[resolution-limited scaling with dataset size]] holds.
