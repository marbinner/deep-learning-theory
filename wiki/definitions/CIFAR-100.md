---
type: definition
kind: object
family: dataset
summary: A labelled set of colour images of 32 by 32 pixels in 100 classes, with 600 images in each class.
axis: [data, target]
source: "[[krizhevsky2009learning]]"
locator: "Section 3.1"
review: draft
---

**CIFAR-100** is a dataset for image classification that was collected in the same way as [[CIFAR-10]]: colour images of $32 \times 32$ pixels, each labelled with one of 100 classes, with 600 images in each class. No class of it is a class of CIFAR-10, and the classes are grouped into 20 superclasses of five classes each.

```quote
In addition to this dataset, we have collected another set [...] 600 images in each of 100 classes. This we call the CIFAR-100 dataset. The methodology for collecting this dataset was identical to that for CIFAR-10. The CIFAR-100 classes are mutually exclusive with the CIFAR-10 classes
```

## Remarks

Section 3.1 of the report gives the division into a training and a test set for CIFAR-10 only.
