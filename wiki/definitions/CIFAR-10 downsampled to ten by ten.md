---
type: definition
kind: object
summary: The CIFAR-10 images reduced to 10 by 10 pixels, the dataset of the CIFAR-10 part of the measurement of critical points.
axis: [data, target]
source: "[[dauphin2014identifying]]"
locator: "Section 7.1.1"
review: draft
---

**CIFAR-10 downsampled to ten by ten** is the [[CIFAR-10]] dataset with every image reduced to $10\times 10$ pixels. The ten classes and the labels are those of CIFAR-10, and the task is the classification of an image into one of them.

```quote
Both MNIST and CIFAR-10 were downsampled to be of size $10\times 10$.
```

## Remarks

- The source gives the size and nothing else: it does not say whether the colour channels are kept, how the reduction is done, or how many images are used. A statement under this condition is about the dataset as the source used it, and adds nothing to what the source says.
- [[MNIST downsampled to ten by ten]] is the same reduction applied to [[MNIST]], and the two are the data on which [[dauphin2014identifying]] measured the distribution of critical points (Section 3 and Section 7.1.1).
