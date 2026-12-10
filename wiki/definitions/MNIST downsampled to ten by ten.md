---
type: definition
kind: object
summary: The MNIST digit images, each downsampled to ten by ten pixels, so that an input has a hundred features.
axis: [data, target]
source: "[[choromanska2015loss]]"
locator: "Section 5.1, \"Neural Network\""
review: draft
---

**MNIST downsampled to ten by ten** is the [[MNIST]] dataset of handwritten digit images with every image reduced to $10\times 10$ pixels, so that an input has $d=100$ features instead of $784$. The labels are the ten digit classes, and the task is the classification of an image into one of them.

```quote
We performed an analogous experiment on a scaled-down version of MNIST, where each image was downsampled to size $10\times 10$.
```

## Remarks

- The source does not say how the downsampling is done, nor how many training examples it uses; it says only that the images are downsampled to that size.
- The dataset is a condition on the data and on the target at once: the pixels are the inputs and the digit is the label. The definition names both parts of the setup for that reason.
- It is not [[MNIST]] itself: the input dimension is a hundred and not seven hundred and eighty-four, and a result about one is not a result about the other.
