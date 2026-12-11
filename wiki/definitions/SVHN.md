---
type: definition
kind: object
family: dataset
summary: A dataset of street-view photographs of house numbers, cropped to 32 by 32 colour images and labelled with one of ten digits.
axis: [data, target]
source: "[[dziugaite2020search]]"
locator: "Appendix C.3"
review: draft
---

**SVHN** (Street View House Numbers) is a dataset of house numbers photographed from street level, cropped to $32 \times 32$ colour images and labelled with the digit they show, in ten classes. Its training and test splits are larger than those of [[CIFAR-10]], and [[dziugaite2020search]] takes a random subset of the training and test images so that the split sizes match those of CIFAR-10.

```quote
We make use of two common vision datasets: CIFAR-10 [10] and SVHN [18]. Both datasets are composed of 32x32 RGB images with 10 classes of natural images, with CIFAR-10’s classes corresponding to animals and vehicles, and SVHN’s classes corresponding to digits cropped from Street View images.
```

## Remarks

- The passage above states how the source uses the dataset; the size of the full dataset is in the source it cites, which this note does not open, so it states no count of images here.
- The class labels are the ten digits, which makes the task a ten-class classification task like [[CIFAR-10]].