---
type: definition
kind: object
family: dataset
summary: A dataset of handwritten digit images in ten classes, with 60,000 training examples of 784 features.
axis: [data, target]
source: "[[belkin2019reconciling]]"
locator: "Table 1 and Appendix B"
review: draft
---

**MNIST** is a dataset of handwritten digit images for classification into ten classes. The dataset has $6 \cdot 10^4$ training examples, each of dimension $d = 784$, with the images converted to grayscale and the maximum range of each feature scaled to the interval $[0,1]$.

```quote
For the image datasets—namely MNIST [24], CIFAR-10 [22], and SVHN [28]—color images are first transformed to grayscale images, and then the maximum range of each feature is scaled to the interval $[0,1]$.
```

## Remarks

- The size of the full training set, the feature dimension and the number of classes are in Table 1 of the source; the passage above is the text that describes the images. The experiments use a random subset of the training set, whose size the statement that cites this note gives.
- The ten classes are the ten digits, which the source encodes as a binary label vector by the one-versus-rest strategy.
