---
type: definition
kind: object
family: dataset
aliases: [TinyImagenet, tiny-imagenet]
summary: "A subset of ImageNet for image classification: 200 of its classes, with 100,000 training and 10,000 validation images of 64 by 64 pixels."
axis: data
source: "[[abai2019densenet]]"
locator: "Section 2"
modality: image
task: "the class of the object shown in the image, one of 200 ImageNet classes"
examples: 110000
classes: 200
input-size: "64 × 64"
built-from: "[[ImageNet]]"
review: draft
---

**Tiny ImageNet** is a subset of [[ImageNet]] for image classification: 200 of the 1,000 ImageNet classes, with 100,000 training images and 10,000 validation images, each of $64 \times 64$ pixels. The source describes it as a modified subset of the original ImageNet dataset, with the 200 classes taken from ImageNet's 1,000 and the images at a resolution of $64 \times 64$ pixels, which makes it harder to extract information from an image than at the resolution of the full dataset ([[abai2019densenet]], Section 2).

```quote
The Tiny ImageNet dataset [4] is a modified subset of the original ImageNet dataset [1]. Here, there are 200 different classes instead of 1000 classes of ImageNet dataset, with 100,000 training examples and 10,000 validation examples. The resolution of the images is just 64x64 pixels, which makes it more challenging to extract information from it.
```

## Remarks

- The source gives the training and validation counts, 100,000 and 10,000, and says nothing about a test split, so `examples` counts the training and validation images together and no test set is stated.
- The source states that the 200 classes are taken from the 1,000 classes of ImageNet but does not say which 200, how they were chosen, or whether the images are colour or grayscale; `input-size` gives the $64 \times 64$ pixel resolution and no channel count. `synthetic` is left empty: the source does not say whether the images were generated, only that the dataset is a modified subset of the original ImageNet dataset, and `built-from` names [[ImageNet]] because the 200 classes are a subset of the ImageNet classes.
- The source is a report that builds classifiers on the dataset, not the report that collected it; the dataset page that the source cites as its reference [4] was unreachable when this note was written, which is the writer's observation and not a statement of the source.
