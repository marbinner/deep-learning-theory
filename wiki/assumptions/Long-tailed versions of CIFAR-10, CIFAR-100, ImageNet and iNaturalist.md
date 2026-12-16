---
type: assumption
summary: The four image-classification datasets of the measurement are the long-tailed versions of CIFAR-10, CIFAR-100, ImageNet and iNaturalist 2018, the CIFAR ones downsampled per label with an imbalance ratio of 100.
axis: data
source: "[[menon2021longtail]]"
locator: "Section 6.2"
review: draft
---

The training and test data are the long-tailed versions of four image-classification datasets: CIFAR-10 and CIFAR-100, each downsampled per label following the exponential profile with an imbalance ratio $\rho = 100$ between the most and the least frequent class; ImageNet, in its long-tailed version; and iNaturalist 2018, whose class sizes are long-tailed. No balanced version of any of the four is used.

```quote
We present results on the CIFAR-10, CIFAR-100, ImageNet and iNaturalist 2018 datasets. Following prior work, we create “long-tailed versions” of the CIFAR datasets by suitably downsampling examples per label following the Exp profile of Cui et al. (2019); Cao et al. (2019) with imbalance ratio $\rho={\max_{y}\mathbb{P}(y)}/{\min_{y}\mathbb{P}(y)}=100$. Similarly, we use the long-tailed version of ImageNet produced by Liu et al. (2019).
```

> [!notation]
> - $\rho$ — the imbalance ratio between the most and the least frequent class, $\max_y \mathrm{f}_y / \min_y \mathrm{f}_y$; the source writes it `$\rho$` and its class frequencies `$\pi$`.
> - $\mathrm{f}_y$ — the frequency of class $y$; the source writes it `$\pi_{y}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.

## Remarks

- The source does not state the profile of the long-tailed versions of ImageNet and iNaturalist; it cites Liu et al. (2019) for ImageNet-LT, and iNaturalist 2018 is long-tailed as collected.
- The CIFAR datasets are downsampled rather than collected long-tailed, so the condition fixes the construction the measurement runs on, not the original datasets; the base datasets are [[CIFAR-10]], [[CIFAR-100]], [[ImageNet]] and [[iNaturalist]].
- Every statement of [[menon2021longtail]] on real-world data holds under this condition; the synthetic experiment of its Section 6.1 does not use these datasets.