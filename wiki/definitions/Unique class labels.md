---
type: definition
kind: object
axis: target
summary: A class label assigned to each training image so that each image has its own class, so that the label identifies the image rather than describing its content.
source: "[[gu2025memorization]]"
locator: "Section 6"
review: draft
---

**Unique class labels** are labels assigned to the training images so that each image gets its own class, so that the number of classes equals the number of training images. The label identifies the image rather than describing its content.

```quote
We consider an extreme scenario where each training sample in $\mathcal{D}$ is assigned a unique class label, which can be regarded as the case of $C=|\mathcal{D}|$.
```

## Remarks

- The source uses this condition on CIFAR-10, where the usual task has ten classes. With unique labels the number of classes equals the number of training images.
- The source treats unique labels as a condition of their own, distinct from random labels (Section 6 and Appendix D).
- The source compares the conditional model with an unconditional model trained on the same images, so the only difference is the labels.
