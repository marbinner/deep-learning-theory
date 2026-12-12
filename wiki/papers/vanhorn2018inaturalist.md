---
type: paper
title: "The iNaturalist Species Classification and Detection Dataset"
authors: [Grant Van Horn, Oisin Mac Aodha, Yang Song, Yin Cui, Chen Sun, Alex Shepard, Hartwig Adam, Pietro Perona, Serge Belongie]
year: 2018
venue: "CVPR 2018"
arxiv: "1707.06642"
summary: "Introduces the iNat2017 dataset of 5,089 species of plants and animals in 579,184 training images with a long-tailed class distribution, and reports baseline classification and detection results on it."
review: draft
---

## What it shows

- Describes the dataset [[iNaturalist]]: images and labels from the citizen science website iNaturalist, with 5,089 classes from 13 super-classes, and splits of 579,184 training images, 95,986 validation images and 182,707 test images (Abstract, Section 3.2 and Table 2).
- Reports the class imbalance: the largest training class has 435.44 times the images of the smallest (Table 1), and the top 1% most populated classes contain over 16% of the training images (Figure 2).
- Reports bounding boxes for 9 of the 13 super-classes, 561,767 boxes over 449,313 training and validation images, covering 2,854 classes (Section 3.3).
- Reports baseline classification results with ResNets, Inception V3, Inception ResNet V2 and MobileNet; the best is Inception ResNet V2 with squeeze-and-excitation blocks, at 67.74% top-1 and 87.89% top-5 on iNat2017, against 80.2% and 95.21% on the ILSVRC 2012 validation set (Section 4.1 and Table 3).
- Reports baseline detection results with Faster R-CNN on the 2,854-class subset, with an overall average precision of 43.5 (Section 4.2 and Table 5).

## Limits

The bounding boxes are for the super-class of a taxon and not for its fine-grained class, and were collected for only 9 of the 13 super-classes; no boxes were collected for Plantae, Fungi, Protozoa or Chromista (Section 3.3). The detection experiments evaluate on the validation set, and only on images with a single instance and containing the species itself (Section 4.2). The paper states no fixed input size for the dataset: the images were resized to a maximum dimension of 800 pixels, and the classification experiments used $299 \times 299$ crops (Section 3.2 and Section 4.1).