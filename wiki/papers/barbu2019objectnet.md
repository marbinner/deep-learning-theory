---
type: paper
aliases: ["Barbu et al. 2019"]
title: "ObjectNet: A large-scale bias-controlled dataset for pushing the limits of object recognition models"
authors: [Andrei Barbu, David Mayo, Julian Alverio, William Luo, Christopher Wang, Dan Gutfreund, Joshua B. Tenenbaum, Boris Katz]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
url: https://proceedings.neurips.cc/paper_files/paper/2019/hash/97af07a14cacba681feacf3012730892-Abstract.html
summary: Introduces ObjectNet, a 50,000-image test set of 313 household object classes whose backgrounds, viewpoints and rotations are controlled, and reports a 40-45% drop in detector performance on it.
review: draft
---

## What it shows

- Introduces ObjectNet, a test set of 50,000 images in 313 household object classes, 113 of which are also ImageNet classes, collected by crowd workers who photograph objects in their own homes with the background, viewpoint and rotation of the object sampled at random (Sections 1 and 3).
- Reports that six detectors trained on ImageNet — AlexNet, VGG-19, ResNet-152, Inception-v4, NASNET-A and PNASNet-5 Large — lose 40-45% of their top-1 and top-5 performance on the 113 ObjectNet classes that overlap ImageNet, relative to their performance on the same classes of ImageNet (Section 4.1 and Figure 1).
- Breaks the loss down by control: for ResNet-152 on the 113 shared classes, top-1 performance varies by 15% with the background, 20% with the rotation and 15% with the viewpoint, and choosing only the better-performing conditions for each control largely restores ImageNet-level performance (Section 4.2 and Figure 6).
- Finds that fine-tuning the last layer of a ResNet-152 on ObjectNet raises top-1 accuracy on the shared classes from 29% without fine-tuning to 39% with 8 images per class and 45% with 16, and to 50% with 64 images per class; on all 313 classes the corresponding accuracies are 23%, 28% and 31% (Section 4.3).
- Reports preliminary human performance of around 95% across seven annotators (Section 5).

## Limits

- The paper states the limits of its collection method: all objects are indoor objects that are easy to manipulate, no object is fixed, dangerous or alive, some rare classes are harder to gather, some correlations between object class and appearance remain, and the poses achieved are still correlated with the class (Section 3).
- The detectors it evaluates are trained on ImageNet and tested on the 113 classes shared with ObjectNet (Section 4.1); the fine-tuning experiments are described as a one-time exception to the rule that no parameters may be updated on ObjectNet images (Sections 1 and 4.3).
