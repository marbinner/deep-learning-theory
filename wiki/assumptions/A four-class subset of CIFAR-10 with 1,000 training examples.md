---
type: assumption
summary: The vision experiments train on a 1,000-example subset of CIFAR-10 containing only the first four classes, with standard channel-wise preprocessing and the squared-loss target encoding.
axis: [data, target]
source: "[[cohen2025understanding]]"
locator: "Appendix B.3"
review: draft
---

The vision architectures in the central flow experiments train on a subset of [[CIFAR-10]] containing 1,000 training examples, all from the first four CIFAR-10 classes. The inputs use the standard preprocessing: subtracting the dataset-wide channel-wise mean and dividing by the dataset-wide channel-wise standard deviation. Under squared loss, the ground truth class is encoded as 1 and the others as 0.

```quote
We test the vision architectures on a subset of CIFAR-10 that contains 1000 training examples, all from the first 4 CIFAR-10 classes. We use the standard preprocessing of subtracting the dataset-wide channel-wise mean, and dividing by the dataset-wide channel-wise standard deviation. When training using MSE loss, we encode the ground truth class as 1 and the others as 0.
```

## Remarks

- The source uses this subset, not the full ten-class CIFAR-10 training set.
- Under squared loss the source encodes the ground truth class as 1 and the others as 0 (Appendix B.3).
