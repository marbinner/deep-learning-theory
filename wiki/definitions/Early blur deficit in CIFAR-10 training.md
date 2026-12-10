---
type: definition
kind: object
summary: The training set in which the first t_0 epochs see each image blurred by downsampling to 8 by 8 pixels and upsampling back, simulating a cataract-like deficit.
axis: data
source: "[[achille2017critical]]"
locator: "Section 2"
models: []
architectures: []
review: draft
---

An **early blur deficit** is a modification of the training data of the first $t_0$ epochs of a training run: every image is downsampled to $8 \times 8$ and then upsampled back to $32 \times 32$ by bilinear interpolation, which blurs the image and destroys small-scale details, and the labels are unchanged. After the deficit the training continues on the uncorrupted data for enough epochs for the network to converge and to see the same number of clean images as the control run.

```quote
To simulate the effect of cataracts, for the first $t_{0}$ epochs the images in the dataset are downsampled to $8\times 8$ and then upsampled back to $32\times 32$ using bilinear interpolation, in practice blurring the image and destroying small-scale details. [...] After that, the training continues for $160$ more epochs, giving the network time to converge and ensuring it is exposed to the same number of uncorrupted images as in the control ($t_{0}=0$) experiment.
```

> [!notation]
> - $t_0$ — the number of epochs at the start of the run during which the training images are blurred.

## Remarks

- The source chose this deficit instead of a Gaussian blur because it has a very similar effect and makes the quantification of the information loss clearer (footnote 1 of the source).
- The deficit changes what the network sees, not what it is asked to predict: the labels and the test set stay the ones of the uncorrupted task.