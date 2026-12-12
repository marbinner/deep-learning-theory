---
type: paper
title: "RandAugment: Practical automated data augmentation with a reduced search space"
authors: ["Ekin Dogus Cubuk", "Barret Zoph", "Jonathon Shlens", "Quoc V. Le"]
year: 2020
venue: "2020 IEEE/CVF Conference on Computer Vision and Pattern Recognition Workshops (CVPRW)"
arxiv: "1909.13719"
doi: 10.1109/CVPRW50498.2020.00359
summary: Introduces RandAugment, a search-free augmentation applying a fixed number of transformations drawn uniformly from a list, each at one shared magnitude tuned by grid search, matching searched policies.
review: draft
---

## What it shows

> [!notation]
> - $N$ — the number of transformations applied to each training image.
> - $M$ — the shared magnitude at which each drawn transformation is applied, on a scale from 0 to 10.

- **The method** (Section 3): the learned probabilities and per-operation magnitudes of [[cubuk2019autoaugment]] are replaced by a parameter-free procedure: for each training image, $N$ transformations are drawn uniformly from a list of 14 operations (identity, autoContrast, equalize, rotate, solarize, color, posterize, contrast, brightness, sharpness, shear-x, shear-y, translate-x, translate-y) and each is applied at the same magnitude, so a policy is expressed by two hyperparameters $N$ and $M$ on a scale from 0 to 10 following the source of AutoAugment. The search space has $14^{N}$ potential policies. The magnitude schedule was compared over constant, random, linearly increasing and random-with-increasing-upper-bound methods, all of which performed equally well, and the constant magnitude was chosen for having a single hyperparameter (Appendix A.1.1, Table 7).
- **Optimal augmentation strength depends on model and dataset size** (Section 4.1, Figure 3): on CIFAR-10 with Wide-ResNet-28 architectures of varying width, the optimal distortion magnitude grows monotonically with network size, and with training set size (1K, 4K, 10K examples), which the source reads as evidence that a policy searched on a small proxy task may be sub-optimal for a larger target task.
- **Classification** (Section 4, Tables 2 and 3): with the same list of transformations on CIFAR-10, CIFAR-100, SVHN and ImageNet, RandAugment matches or surpasses AutoAugment and Fast AutoAugment; on EfficientNet-B7 it reaches 85.0% top-1 accuracy on ImageNet, stated as a new state of the art, 1.0% above baseline augmentation. On CIFAR-10 the optimal settings were $N = 3$ with $M \in \{4, 5, 7, 9, 11\}$ (Appendix A.2.1).
- **Object detection** (Section 4.5, Table 4): on COCO with RetinaNet backbones, RandAugment improves mAP over the baseline by 1.3 points for ResNet-101 and 2.0 points for ResNet-200, and is within 0.3 mAP of AutoAugment, which used bounding-box-specific transformations and about 15,000 GPU hours of search against six hyperparameter settings for RandAugment.
- **Sensitivity to the transformation list** (Section 4.6, Figures 4 and Table 5): median validation accuracy on CIFAR-10 with Wide-ResNet-28-2 improves as more of the 14 transformations are included, though even two of them give more than 1% average improvement; rotate helps most on average and posterize hurts.
- **Learning the selection probabilities** (Section 4.7, Table 6): a first-order density-matching approximation that learns the selection probabilities by differentiating through the augmentation gives small further gains over uniform selection on CIFAR-10 and reduced CIFAR-10, but costs $14N$ transformations per image.

## Limits

All results are empirical, on image classification and one object-detection task with convolutional networks; the paper proves nothing about why the augmentation works. The claim that the optimal strength grows with model and dataset size is an observation over a family of Wide-ResNet models on CIFAR-10, not a theorem. The paper does not state what the transformations do to the labels or to the class-conditional distribution.