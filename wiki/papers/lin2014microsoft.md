---
type: paper
title: "Microsoft COCO: Common Objects in Context"
authors: [Tsung-Yi Lin, Michael Maire, Serge Belongie, Lubomir Bourdev, Ross Girshick, James Hays, Pietro Perona, Deva Ramanan, C. Lawrence Zitnick, Piotr Dollár]
year: 2014
venue: "European Conference on Computer Vision (ECCV) 2014, abridged version; the arXiv version is extended"
arxiv: "1405.0312"
summary: Introduces the MS COCO dataset of photographs of everyday scenes, with per-instance segmentations for 80 of its 91 object categories and five captions for each image, and compares it with PASCAL VOC, ImageNet and SUN.
review: draft
---

## What it shows

- Introduces a dataset of images of complex everyday scenes containing common objects in their natural context, with the objects labelled by per-instance segmentations for precise localization (Abstract, Section I).
- Reports the size and composition of the dataset: 91 common object categories, 82 of them with more than 5,000 labeled instances, and 2,500,000 labeled instances in 328,000 images (Abstract, Section I, Section V).
- Reports that the images are collected from Flickr, most of them by searching for pairs of object categories, or an object and a scene category, with the aim that a majority of the images are non-iconic (Section III-B).
- Describes the annotation of each image in three crowd-worker stages, category labelling, instance spotting and instance segmentation, and a verification stage for the segmentations (Section IV).
- Reports the dataset splits: 82,783 training, 40,504 validation and 40,775 test images in the 2014 release, and 165,482, 81,208 and 81,434 in the cumulative 2015 release, with annotations released for the training and validation images and not for the test images (Section VI).
- Reports baseline detection and segmentation results with a Deformable Parts Model, and finds average detection performance on MS COCO lower than on PASCAL VOC by nearly a factor of two (Section VII, Table I).

## Limits

- The paper states no theorem; it reports the composition of a dataset and baseline experiments, and its statistics are those of the releases it describes.
- Caption annotation is announced in one paragraph and its statistics are left to a separate publication, so the paper states only that five written captions were added to each image (Section IV-E).
- The detection baselines were run on a subset of 55,000 images before the final train, validation and test split, and the paper says baselines on the test set will be added once the evaluation server is complete (Section VII).
- The baseline detector is a Deformable Parts Model; the paper reports no experiment with a deep network.
