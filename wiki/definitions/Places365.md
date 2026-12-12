---
type: definition
kind: object
family: dataset
summary: "An image dataset of 365 scene categories, with 1,803,460 training images in its standard split, for scene classification."
axis: [data, target]
source: "[[zhou2016places]]"
locator: "Section II-C1"
modality: image
task: "classification of an image into one of 365 scene categories"
examples: 1803460
classes: 365
synthetic: no
review: draft
---

**Places365** is an image dataset for scene classification: 365 scene categories, the categories of the Places Database that have more than 4,000 images each, and photographs of scenes labelled with one of them. Its standard split, Places365-Standard, has 1,803,460 training images, between 3,068 and 5,000 per class, a validation set of 50 images per class and a test set of 900 images per class; Places365-Challenge has the same categories and the same validation and test sets, with 8 million training images ([[zhou2016places]], Section II-C1).

```quote
Here we describe four subsets of Places as benchmarks. [...] Two new benchmarks were added: from the 434 categories, we selected 365 categories with more than 4000 images each to create Places365-Standard and Places365-Challenge. [...] Places365-Standard has 1,803,460 training images with the image number per class varying from 3,068 to 5,000. The validation set has 50 images per class and the test set has 900 images per class.
```

## Remarks

- `examples` is the 1,803,460 training images of Places365-Standard, the number the paper states for that split; the validation and test sets are described in the statement and are not counted in it.
- `input-size` is empty: the paper states no fixed size of an input image, only that the downloaded images are colour images of at least $200 \times 200$ pixels (Section II-B1).
- The paper reports its scene-classification experiments on Places365-Standard (Section II-C1) and released Places365-Challenge for the Places Challenge 2016, held with ECCV 2016 (Section II-C1).
- The paper notes that an environment is inherently described by several labels, so that top-1 accuracy might be an ill-defined measure for many of the 365 categories (Section III-A).
