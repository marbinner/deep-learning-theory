---
type: paper
title: "The PASCAL Visual Object Classes Challenge: A Retrospective"
aliases: ["Everingham et al. 2015"]
authors: [Mark Everingham, S. M. Ali Eslami, Luc Van Gool, Christopher K. I. Williams, John Winn, Andrew Zisserman]
year: 2015
venue: "International Journal of Computer Vision 111(1):98-136"
doi: 10.1007/s11263-014-0733-5
url: http://host.robots.ox.ac.uk/pascal/VOC/pubs/everingham15.pdf
summary: Reviews the PASCAL VOC challenge from 2008 to 2012, its five tasks, its datasets and annotation procedure, and the methods that took part in the VOC2012 challenge.
review: draft
---

## What it shows

- Describes the challenge as a publicly available dataset of images from Flickr with ground-truth annotation and standardised evaluation software, together with an annual competition and workshop, and names the three principal tasks (classification, detection, segmentation) and two taster tasks (action classification, person layout) (Section 1).
- States that there is complete annotation for the twenty classes, with bounding boxes for every instance and attributes including orientation, occlusion, truncation and difficulty, and that the annotations of the test set are not released (Section 2.2).
- States that from 2009 the data of all tasks consists of the previous years' images augmented with new images, while in 2008 and earlier an entirely new dataset was released each year for the classification and detection tasks (Section 2.2).
- Reports that between 2008 and 2012 the main dataset grew from 4,332 images and 12,684 objects to 11,540 images and 31,561 objects, and the segmentation dataset from 1,023 images and 2,369 objects to 2,913 images and 6,934 objects (Section 6).
- Reports the statistics of the VOC2012 training and validation sets in Table 3 and Figure 2, which shows the main VOC2012 dataset for training and validation images only (Section 2.2, Figure 2).

## Limits

- The paper reviews the challenge and the state of the art on it; it states no theorem, and its numbers are statistics of the released datasets and measurements of the submitted methods.
- The dataset statistics it reports for 2012 are those of the training and validation sets, since the test annotations are not released (Section 2.2).
