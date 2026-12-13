---
type: paper
title: "Random Erasing Data Augmentation"
authors: ["Zhun Zhong", "Liang Zheng", "Guoliang Kang", "Shaozi Li", "Yi Yang"]
year: 2020
venue: "Proceedings of the AAAI Conference on Artificial Intelligence (AAAI 2020), Vol. 34, pp. 13001-13008"
arxiv: "1708.04896"
doi: 10.1609/aaai.v34i07.7000
summary: Introduces Random Erasing, a data augmentation that erases a randomly sized and randomly placed rectangle of each training image with random values, with reported improvements in classification, detection and person re-identification.
review: draft
---

## What it shows

- Introduces **Random Erasing** (Section 4.1, Algorithm 1): each image of a mini-batch undergoes the operation with probability $p$ and is kept unchanged with probability $1-p$; when it is chosen, a rectangle of random area — its area drawn between a minimum and a maximum fraction of the image area — and random aspect ratio is placed at a random location fully inside the image, and every pixel of the rectangle is assigned a random value in $[0, 255]$; the location is redrawn until the rectangle fits inside the image.
- Reports that erasing with random values achieves approximately performance equal to erasing with the ImageNet mean pixel value, and both outperform erasing with the constants 0 or 255 (Section 5.1.2, Table 2).
- Reports consistent test-error improvements on CIFAR-10, CIFAR-100 and Fashion-MNIST across twelve architectures, including a state-of-the-art 3.08% top-1 error on CIFAR-10 with WRN-28-10 (Section 5.1.2, Table 1).
- Reports that Random Erasing is complementary to random flipping and random cropping: applied together they reach 4.31% test error on CIFAR-10 with ResNet18 (pre-act), against 5.17% for the baseline without augmentation (Section 5.1.2, Table 4).
- Reports that dropout on the image layer and random noise added pixel by pixel to the input do not improve accuracy, at any strength tried, where Random Erasing does (Section 5.1.2, Table 3).
- Reports that on CIFAR-10 test images occluded by a random rectangle, a model trained with Random Erasing degrades slowly: at an occluded area of half the image its error is 56.36% against 75.04% for the baseline (Section 5.1.2, Figure 5).
- Reports improvements of Random Erasing over a Fast-RCNN detector on PASCAL VOC 2007 with three schemes of where to erase (image-aware, object-aware, or both; Section 5.2, Table 5) and over IDE, TriNet and SVDNet on Market-1501, DukeMTMC-reID and CUHK03 (Section 5.3, Tables 6-9).
- States that Random Erasing requires no parameter learning and can be integrated with most CNN-based recognition models without changing the learning strategy (Section 1), and that it generates images with very little computation, in effect computationally free (Section 2).

## Limits

All results are experiments on convolutional networks trained on image classification, object detection and person re-identification; the paper proves nothing about why Random Erasing regularizes, and its account of the mechanism (robustness to occlusion, reduced over-fitting) is its interpretation of the measured errors. The hyperparameters ($p = 0.5$, area ratio from $0.02$ to $0.4$ for classification and to $0.2$ for detection and re-identification, aspect ratio between `r_1 = 0.3` and `r_2 = 1/0.3`) are set by the source's experiments, not derived (Sections 5.1.2, 5.2.1 and 5.3.1). The comparison with dropout and random noise is at the image layer only.
