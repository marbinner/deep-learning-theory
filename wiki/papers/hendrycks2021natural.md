---
type: paper
title: "Natural Adversarial Examples"
authors: [Dan Hendrycks, Kevin Zhao, Steven Basart, Jacob Steinhardt, Dawn Song]
year: 2021
venue: "Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR) 2021"
arxiv: "1907.07174"
doi: 10.1109/CVPR46437.2021.01501
summary: Introduces ImageNet-A, 7,500 natural unmodified images of 200 ImageNet classes collected by adversarial filtration that transfer to unseen models, and reports that architecture changes improve accuracy more than data augmentation.
review: draft
---

## What it shows

- Introduces two datasets collected by adversarial filtration: ImageNet-A, a test set of natural adversarial examples that cause classification error, and ImageNet-O, a test set for out-of-distribution detection (Sections 1 and 3.1).
- Describes ImageNet-A: 7,500 real-world, unmodified images, chosen from a 200-class subset of ImageNet-1K's 1,000 classes, downloaded from iNaturalist, Flickr and DuckDuckGo, filtered by an ensemble of ResNet-50s (images correctly classified under 10-crop classification, or given more than 15% confidence on the correct class, are removed; each confusion appears at most 15 times in the shortlist) and manually selected (Section 3.1).
- Reports that ImageNet-A examples transfer to models unseen during collection: a DenseNet-121 obtains around 2% accuracy, an accuracy drop of approximately 90% (Abstract), and a ResNet-50 trained from scratch obtains 2.17% top-1 accuracy (Section 4, "Data Augmentation").
- Reports that popular data augmentation techniques improve the ResNet-50 baseline by at most about 5% on ImageNet-A, and that an order of magnitude more labeled training data (ImageNet-21K pretraining) raises the accuracy by 9.24% (Section 4).
- Reports that architecture changes improve ImageNet-A accuracy more: larger ResNets, grouped convolutions (ResNeXt), self-attention (Squeeze-and-Excitation), Res2Net blocks, and vision Transformers, with a Res2Net-152 reaching 22.4% and a DeiT-base 28.2% (Section 4 and Table 1).
- Reports that the images remain classifiable by humans: the authors estimate their graduate students' accuracy on ImageNet-A at approximately 90% (Section 3.1), and that the distribution shift is large, with a Fréchet Inception Distance of 50.40 between ImageNet-A and ImageNet's validation set (Section 3.1).
- Reports that ImageNet-O, 2,000 adversarially filtered out-of-distribution examples from ImageNet-22K, drops the out-of-distribution detection performance of models to near random chance levels (Abstract and Section 3.1).

## Limits

- The paper states no theorem; every finding is an experiment on the datasets it collected.
- The examples are chosen by adversarial filtration against fixed ResNet-50 classifiers, so the collection is tailored to one architecture family, although the paper shows the examples transfer to other families it tests.
- The metric for ImageNet-A is the top-1 accuracy on the 200 classes of the set; the paper does not report a metric over a fixed larger class set.
- The paper gives no fixed input size for its images.
