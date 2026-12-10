---
type: definition
kind: object
axis: [data, target]
summary: "A labelled set of 62,000 handwritten digit images, each rotated by a random angle, split into 10,000 training, 2,000 validation and 50,000 test images."
aliases: [MNIST-rot]
source: "[[cohen2016group]]"
locator: "Section 8.1"
review: draft
---

**Rotated MNIST** is the data set that [[cohen2016group]] uses: 62,000 images of handwritten digits, each rotated by a random angle, split into 10,000 training, 2,000 validation and 50,000 test images. The task is to label each image with its digit.

```quote
The rotated MNIST dataset (Larochelle et al., 2007) contains $62000$ randomly rotated handwritten digits. The dataset is split into a training, validation and test sets of size $10000$, $2000$ and $50000$, respectively.
```

## Remarks

- The source calls the data set "MNIST-rot" in its introduction and "the rotated MNIST dataset" in Section 8.1; this note uses the latter name and keeps "MNIST-rot" as an alias.
- The rotations are random; the source does not report their distribution.
