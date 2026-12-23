---
type: paper
title: "Dataset Distillation by Matching Training Trajectories"
authors: [George Cazenavette, Tongzhou Wang, Antonio Torralba, Alexei A. Efros, Jun-Yan Zhu]
year: 2022
venue: "IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR 2022)"
arxiv: "2203.11932"
summary: "Makes a small synthetic image set by optimizing its pixels such that a network trained on it for a few steps arrives where training on the real data leads after many steps."
review: draft
---

## What it shows

- **The method (Section 3).** Networks are trained on the real data, and their weights are stored after each epoch. A new network starts from stored weights and makes a few steps of gradient descent on the synthetic images. The squared distance of its weights from the stored weights of a later epoch, divided by the squared distance that the real training moved, is the loss for the pixels. It is differentiated through all these steps. The learning rate on the synthetic images is optimized too.
- **Results.** With 1, 10 and 50 synthetic images per class a convolutional network trained on them reaches a test accuracy of 46.3%, 65.3% and 71.5% on [[CIFAR-10]] (Section 4). The method also works for subsets of ImageNet with $128\times128$ pixels.
- The authors tried to match the outputs of the networks in place of the weights and saw no clear improvement (Section 3.2).

## Limits

- The path to be followed comes from training on real data. The paper does not ask which paths can be reached by a choice of the data, and it has no theorem.
- Pieces of a path are matched, each from its own stored start. The distance along a whole run is measured but not controlled.
- What is said here was read in version 1 on arXiv: Section 3, the results on CIFAR-10 and Section 5.
