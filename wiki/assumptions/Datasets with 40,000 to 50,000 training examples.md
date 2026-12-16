---
type: assumption
summary: "The source reports 50,000 training examples for LMS-5 and MS-5, 40,000 for ^LMS-7, and 50,000 training and 10,000 test images for MNIST-CIFAR; it does not separately report MS-(5,7)."
axis: regime
source: "[[shah2020pitfalls]]"
locator: "Section 3.1 and Appendix B"
review: draft
---

The source reports $50,000$ examples for LMS-5 and MS-5 and $40,000$ for ^LMS-7; MNIST-CIFAR has $50,000$ training and $10,000$ test images. The source does not separately report the training sample size for MS-(5,7).

```quote
The training and test datasets comprise 50,000 and 10,000 images of size $3\times 64\times 32$.
[...]
we use sample sizes of $50000$ for LMS-5 and MS-5 and $40000$ for ^LMS-7.
```

## Remarks

The source states that these sample sizes are large enough for the models to learn the complex features and reach optimal test accuracy when the simplest feature is absent. The listed sample sizes cover LMS-5, MS-5 and ^LMS-7; the source does not separately report the size used for MS-(5,7).
