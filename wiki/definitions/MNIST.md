---
type: definition
kind: object
summary: A dataset of handwritten digit images for classification, split into 60,000 training images and 10,000 test images.
axis: [data, target]
source: "[[simsekli2019tail]]"
locator: "Section 3, Experimental Setup and Methodology"
review: draft
---

**MNIST** is a dataset of handwritten digit images for image classification. The source splits it at random into a training set of 60,000 images and a test set of 10,000 images.

```quote
We randomly split the MNIST dataset into train and test parts of sizes $60$K and $10$K
```

## Remarks

- The ten classes are the digits $0$ to $9$; [[Binary MNIST task]] groups them into $0$ to $4$ and $5$ to $9$.
- This note records the dataset as [[simsekli2019tail]] uses it. [[CIFAR-10]] and [[CIFAR-100]] are the other datasets of those experiments.
