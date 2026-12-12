---
type: definition
kind: object
family: dataset
aliases: [iNat2017]
summary: "The iNat2017 dataset of 857,877 images of 5,089 species of plants and animals, collected from iNaturalist, with a long-tailed class distribution."
axis: data
source: "[[vanhorn2018inaturalist]]"
locator: "Abstract, Section 2 and Section 3"
modality: image
task: "the species of the organism in the image, and its bounding box"
examples: 857877
classes: 5089
input-size: "max dimension 800 px"
synthetic: false
review: draft
---

**iNaturalist**, called **iNat2017** by its source, is a dataset for species classification and object detection: 857,877 images of plants and animals from 5,089 species, collected from the citizen science website iNaturalist and identified by its community. The dataset is split into 579,184 training, 95,986 validation and 182,707 test images. The split is made by observer rather than by image, so that, for each taxon, the camera equipment, location and background of one observer stay within one split, and the test images come from observers held out from the training split of that taxon. Each image is resized to have a maximum dimension of 800 pixels. The 5,089 species are grouped into 13 super-classes and their sizes are long-tailed: the largest class has 435.44 times the training images of the smallest. Bounding boxes were annotated for 9 of the 13 super-classes, 561,767 boxes from 449,313 images in the training and validation sets, covering 2,854 classes.

```quote
To encourage further progress in challenging real world conditions we present the iNaturalist species classification and detection dataset, consisting of 859,000 images from over 5,000 different species of plants and animals. It features visually similar species, captured in a wide variety of situations, from all over the world. Images were collected with different camera types, have varying image quality, feature a large class imbalance, and have been verified by multiple citizen scientists.
```

## Remarks

- The abstract gives "859,000 images" and "over 5,000 different species". The exact sizes are 579,184, 95,986 and 182,707 images in the three splits (Section 3.2), which sum to 857,877 and are the value of `examples`, and 5,089 classes (Table 1 and Table 2). The abstract's 859,000 is 1,123 more than the 857,877 of the three splits; the paper does not say that the abstract rounds that total.
- The imbalance ratio of 435.44 is the number of images in the largest class divided by the number in the smallest, over the training set (Table 1); Figure 2 reports that the top 1% most populated classes hold over 16% of the training images.
- The images are not a fixed size: each was resized to a maximum dimension of 800 pixels, which is what `input-size` records. The classification experiments of the paper use images of $299 \times 299$ pixels (Section 4.1).
- The bounding boxes are of the super-class of the organism and not of its fine-grained species, and were collected for nine of the thirteen super-classes; none were collected for Plantae, Fungi, Protozoa or Chromista, whose instances are difficult to box (Section 3.3).