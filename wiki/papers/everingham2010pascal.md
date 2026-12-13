---
type: paper
title: "The PASCAL Visual Object Classes (VOC) Challenge"
aliases: ["Everingham et al. 2010"]
authors: [Mark Everingham, Luc Van Gool, Christopher K. I. Williams, John Winn, Andrew Zisserman]
year: 2010
venue: "International Journal of Computer Vision 88(2):303-338"
doi: 10.1007/s11263-009-0275-4
url: http://host.robots.ox.ac.uk/pascal/VOC/pubs/everingham10.pdf
summary: Describes the PASCAL VOC challenge and its dataset of annotated Flickr photographs, and the classification, detection, segmentation and person layout tasks with their evaluation, for the VOC2007 release of 9,963 images in 20 object classes.
review: draft
---

## What it shows

- Defines the PASCAL Visual Object Classes challenge as a publicly available dataset of images and annotation with standardised evaluation software, together with an annual competition and workshop, organised annually from 2005 (Section 1).
- Describes the collection of the VOC2007 dataset: 500,000 images retrieved from Flickr with keyword queries for the 20 classes, exact and near duplicates removed, and 44,269 images considered for annotation, of which 9,963 were annotated with 24,640 object instances (Sections 3.1 and 3.5).
- The dataset annotates 20 object classes, up from 4 in VOC2005 and 10 in VOC2006, and divides them into vehicles, animals, household objects and people (Section 3.2, Figure 2).
- Every annotated object has a class, an axis-aligned bounding box, and from VOC2006 a viewpoint, a truncation flag and a difficulty flag, with occlusion added for VOC2008 (Section 3.3).
- Defines the two principal tasks, classification (whether an image contains at least one instance of each class) and detection (the bounding boxes of the instances of each class), and the two taster tasks, pixel-level segmentation and person layout (Section 2).
- Divides the data into a training/validation set (trainval) and a test set, with the trainval set further divided into suggested training and validation sets; VOC2007 has 5,011 trainval images and 4,952 test images (Section 3.5, Table 2).

## Limits

- The paper describes the VOC2007 release and the challenges up to and including 2007, with the changes made for VOC2008; the challenges of 2008 to 2012 are described in [[everingham2015pascal]].
- The statistics are those of the annotated dataset, not of Flickr: the 500,000 downloaded images were filtered by de-duplication and by the annotation guidelines (Sections 3.1 and 3.5).
- The paper reports the accuracy of the annotation as one reported error in VOC2007 and otherwise states the procedure by which it was checked, not a measured error rate (Section 3.4).
