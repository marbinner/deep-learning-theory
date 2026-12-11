---
type: paper
title: "The Caltech-UCSD Birds-200-2011 Dataset"
aliases: ["Wah et al. 2011"]
authors: [Catherine Wah, Steve Branson, Peter Welinder, Pietro Perona, Serge Belongie]
year: 2011
venue: "Caltech Computation and Neural Systems Technical Report CNS-TR-2011-001"
url: "https://authors.library.caltech.edu/records/cvm3y-5hh21"
summary: "The technical report of CUB-200-2011: 11,788 images of 200 bird species with bounding boxes, part locations and attribute labels, and benchmarks of species categorization and part localization."
review: draft
---

## What it shows

- Describes the dataset [[CUB-200-2011]]: an extended version of CUB-200 with roughly double the number of images per category (Abstract), containing 11,788 images of 200 bird species; the images were harvested with Flickr image search and filtered by Mechanical Turk users, and each is annotated with a bounding box, part locations and attribute labels (Section 2).
- States the annotations: a vocabulary of 28 attribute groupings and 312 binary attributes, all visual; 15 parts annotated by pixel location and visibility, the ground-truth part locations being the median over five Mechanical Turk users per image (Section 2).
- Introduces three benchmarks with baseline experiments: localized species categorization from the ground-truth part locations, part localization, and species categorization/detection from the full uncropped images. For the two categorization benchmarks it gives a baseline accuracy of 17.3% with colour histograms and histograms of vector-quantized SIFT descriptors with a linear SVM, and of 10.3% with a universal bird detector followed by a localized species classifier; its Figure 7 shows the results at 5 and at 52 training images per class. For part localization it gives an average error of 2.47 standard deviations with HOG-based part detectors and a mixture of tree-structured pictorial structures (Section 4).

## Limits

The report gives no train/test split of its own and defines no metric beyond the classification accuracy of its benchmarks and the normalized part-localization error; the number of images per class and the image sizes are shown in the histograms of its Figure 6. The dataset's images overlap with images in ImageNet, as the dataset page of the Caltech vision lab warns.
