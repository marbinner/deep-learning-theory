---
type: paper
title: "Improved Regularization of Convolutional Neural Networks with Cutout"
authors: ["Terrance DeVries", "Graham W. Taylor"]
year: 2017
venue: "arXiv preprint"
arxiv: "1708.04552"
summary: Introduces cutout, a regularizer for convolutional networks that zeroes a randomly placed square region of each input image during training, and reports state-of-the-art test errors on CIFAR-10, CIFAR-100 and SVHN with it.
review: draft
---

## What it shows

- Introduces **cutout** (Section 3): during each epoch of training, a fixed-size zero-mask is applied to a random location of each input image, with the mask allowed to hang outside the image borders, which the source finds critical to good performance.
- Reports that cutout applied to ResNet18 and WideResNet (WRN-28-10) models improved test error by 0.4 to 2.0 percentage points on CIFAR-10 and CIFAR-100, and applied to shake-shake regularization models by 0.3 and 0.6 percentage points, and yielded state-of-the-art results of 2.56% on CIFAR-10, 15.20% on CIFAR-100 and 1.30% on SVHN (Section 4, Table 1).
- Reports a grid search over the patch size: validation accuracy rises with the cutout size to an optimum and then falls below the baseline; the chosen sizes were 16x16 pixels on CIFAR-10, 8x8 on CIFAR-100, 20x20 on SVHN and 24x24 or 32x32 on STL-10 (Sections 4.1-4.3).
- Reports that cutout forces networks to use a wider variety of features: in a ResNet18 the shallow layers show a general increase in activation strength and deeper layers show more activations in the tail of the distribution (Section 4.4).
- Reports that an early targeted version, which masked the maximally activated features read from stored feature maps, performed just as well as randomly removing fixed-size regions, so the simpler version is the one studied.

## Limits

All results are experiments on image classification with convolutional networks on CIFAR-10, CIFAR-100, SVHN and STL-10; the paper proves nothing about why cutout regularizes, and its account of the mechanism (using the full context of the image) is its interpretation of the measured activations. The patch size is tuned by a separate validation split on each dataset, and the paper does not state a rule for choosing it beyond that search.
