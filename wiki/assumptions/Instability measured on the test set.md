---
type: assumption
summary: "The instability and error of the networks are computed from the test set, the error the instability analysis is measured with respect to."
axis: data
source: "[[frankle2020linear]]"
locator: "Section 3 and Appendix F"
review: draft
---

The instability and the error the instability analysis is measured with respect to are computed from the test set: the source trains each network or subnetwork to its rewinding point, forks two copies with different samples of SGD noise, and measures the error barrier along the segment between the final copies on the test set. It reports train-error data in the appendices, and for the sparse subnetworks of Section 4 it measures only the test-set quantities.

```quote
For ResNet-50 and Inception-v3, train instability follows the same trend as test instability but is slightly higher at all points, meaning train set stability occurs later for ResNet-50 and does not occur in our range of analysis for Inception-v3. Going forward, we present all results with respect to test error for simplicity and include corresponding train error data in the appendices. [...] In Section 4, we only measure instability and error on the test set.
```

## Remarks

- The condition names which error the instability is computed from, not which data the networks train on: the datasets the runs use are named by their own conditions, such as [[CIFAR-10]] and [[ImageNet]].
- For the smallest network of the source, trained on [[MNIST]], train and test instability are essentially identical, so on that network the choice does not move the stability points; for ResNet-50 train-set stability occurs later and for Inception-v3 it does not occur within the source's range of analysis.