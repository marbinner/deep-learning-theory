---
type: definition
kind: object
summary: The large labelled image dataset that the vision transformers and ResNets of Raghu et al. are pretrained on, and on whose held-out images the layer comparisons of two of their figures are made.
axis: [data, target]
source: "[[raghu2021vision]]"
locator: "Section 3 and Appendix A"
review: draft
---

**JFT-300M** is the labelled image dataset that [[raghu2021vision]] uses to pretrain the vision transformers and the ResNets it compares, for image classification, and it is the dataset on which the representation similarities of its Figures 1 and 2 are computed, on images that the models did not see during training. The same paper also compares models pretrained on [[ImageNet]] and on standard transfer-learning benchmarks.

```quote
Unless otherwise specified, models are trained on the JFT-300M dataset [40], although we also investigate models trained on the ImageNet ILSVRC 2012 dataset [12, 37] and standard transfer learning benchmarks [50, 14]. [...] Figures 1, 2, 9, and 10 use images from the JFT-300M dataset that were not seen during training, while Figures 6, 3, 4, 5 7, 8, and 12 use images from the ImageNet 2012 validation set.
```

## Remarks

- The paper takes the dataset from its reference [40] and describes it no further; this wiki has no note of that paper, so it says nothing here about how the images of JFT-300M were collected, how many classes they have, or how many images there are beyond the name.
- The paper reports that it observed no meaningful difference between representations of images drawn from ImageNet and images drawn from JFT-300M, which is why some of its figures use one and some the other (Appendix A).
