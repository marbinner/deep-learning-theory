---
type: definition
kind: object
family: dataset
aliases: [ImageNet 2012 classification dataset, ILSVRC]
summary: An image classification data set of 1000 classes, with 1.28 million training images and 50,000 validation images.
axis: [data, target]
source: "[[he2016deep]]"
locator: "Section 4.1"
review: draft
---

**ImageNet** is a data set for image classification: the ImageNet 2012 classification dataset, which has 1000 classes. Its models are trained on its 1.28 million training images and evaluated on its 50,000 validation images, by the top-1 and the top-5 error rate; a further 100,000 test images are scored by a test server that the authors do not run themselves ([[he2016deep]], Section 4.1).

```quote
We evaluate our method on the ImageNet 2012 classification dataset [36] that consists of 1000 classes. The models are trained on the 1.28 million training images, and evaluated on the 50k validation images. We also obtain a final result on the 100k test images, reported by the test server. We evaluate both top-1 and top-5 error rates.
```

## Remarks

- The numbers above are the ones the source of this wiki page gives for the data set; the wiki has no note of the paper that collected it, and so says nothing about how its images were chosen or labelled.
- The source gives the classes as 1000 and the label of an image as one of them, and says nothing further about how they are organised; what it measures is the top-1 and the top-5 error, the fraction of the validation images whose correct class the model does not rank first and does not rank among its first five. [[CIFAR-10]] is the smaller data set of the same kind that the same source uses for its second experiment.
