---
type: paper
title: "CutMix: Regularization Strategy to Train Strong Classifiers with Localizable Features"
authors:
  - Sangdoo Yun
  - Dongyoon Han
  - Seong Joon Oh
  - Sanghyuk Chun
  - Junsuk Choe
  - Youngjoon Yoo
year: 2019
venue: "2019 IEEE/CVF International Conference on Computer Vision (ICCV), 6022–6031"
arxiv: "1905.04899"
doi: 10.1109/iccv.2019.00612
summary: Introduces CutMix, an augmentation that pastes a patch of one training image into another and mixes the labels by the area of the patch.
review: draft
---

## What it shows

- CutMix mixes two training samples by cutting a rectangular region of one image and pasting it into another, with the labels mixed in proportion to the area of the pasted patch (Section 3.1, Equation 1). The mixing ratio is drawn from a beta distribution with both parameters equal to one in the main experiments, and the rectangle is drawn uniformly, with the aspect ratio of the image, covering the fraction one minus the mixing ratio of the image (Equation 2).
- On ImageNet classification with ResNet-50, CutMix reaches 21.40% top-1 error against 23.68% for the baseline, 22.93% for Cutout and 22.58% for Mixup (Table 3). On CIFAR-100 with PyramidNet-200 it reaches 14.47% top-1 error against 16.45% for the baseline (Table 5).
- CutMix-trained ImageNet models localize better than the baseline and than Cutout- or Mixup-trained models in weakly supervised object localization, and transfer better to Pascal VOC detection and MS-COCO image captioning (Tables 9 and 10).
- The paper reports that CutMix-trained classifiers are more robust to adversarial, occluded and in-between-class inputs, and less over-confident out of distribution, than the baseline, and more robust to the adversarial inputs than Cutout and Mixup (Section 4.4, Table 11, Table 12 and Figure 6).

## Limits

The measurements are image classification on ImageNet, CIFAR-10 and CIFAR-100 with ResNet, ResNeXt and PyramidNet classifiers; the localization experiments use VGG-GAP, a modified VGG-16, and ResNet-50 as backbones, and the detection and captioning experiments use ResNet-50 as the backbone; the paper states no theorem about generalization, and its explanations of why CutMix helps are hypotheses supported by class activation maps and by the comparisons (Section 3.2). The augmentation is defined for images and one-hot class labels. The main experiments fix the beta parameter to one; the ablation on CIFAR-100 varies it over 0.1, 0.25, 0.5, 1.0, 2.0 and 4.0 (Section 4.1.3).
