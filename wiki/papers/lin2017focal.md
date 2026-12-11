---
type: paper
title: "Focal Loss for Dense Object Detection"
authors: [Tsung-Yi Lin, Priya Goyal, Ross Girshick, Kaiming He, Piotr Dollár]
year: 2017
venue: "Proceedings of the IEEE International Conference on Computer Vision (ICCV), 2017, pp. 2999-3007"
arxiv: "1708.02002"
doi: 10.1109/ICCV.2017.324
summary: Introduces the focal loss, which reshapes cross entropy by a factor that down-weights well-classified examples, and trains RetinaNet, a dense one-stage detector, with it to match two-stage detectors on COCO.
review: draft
---

## What it shows

- The extreme foreground–background class imbalance of a densely sampled one-stage detector, about 1:1000, is the central cause of the accuracy gap between one-stage and two-stage detectors (Section 1, Section 3).
- The focal loss multiplies the cross-entropy loss of an example by a modulating factor that decays as the model's estimated probability of the true class grows toward 1, with a tunable focusing parameter; well-classified examples have that probability near 1 and their loss is down-weighted, while misclassified examples keep the cross-entropy loss (Section 3.2, Equation 4).
- The balance variant of the focal loss weights class 1 by a balance weight and class 0 by one minus that weight, with the weight in the unit interval; the experiments use the weight 0.25 of the rare class with the focusing parameter 2 that worked best there; with the focusing parameter set to zero the loss is the cross-entropy loss (Section 3.1, Section 3.2, Equations 3 and 5).
- The exact form of the focal loss is not crucial: the appendix's instantiation, which rescales and shifts the input of the logarithm, achieves nearly the same AP as the original form on RetinaNet-50-600 (Appendix A, Table 3).
- Training RetinaNet with the focal loss, at the focusing parameter and balance weight the experiments select, applied to all of the roughly 100k anchors of each image without hard example mining, gives 34.0 AP on the ablation setting (ResNet-50-FPN backbone, 600 pixel scale, Table 1b) and 39.1 AP on COCO test-dev with the RetinaNet-101-800 model (ResNet-101-FPN backbone, trained with scale jitter and for 1.5 times longer, Table 2), above the state-of-the-art two-stage detectors at similar or better speed (Section 4.1, Section 5, Tables 1b and 2).
- On a converged model the loss concentrates on hard examples as the focusing parameter grows: with the default setting of the experiments the vast majority of the loss on negatives comes from a small fraction of samples, while the loss on positives is only mildly affected (Section 5.1, Figure 4).
- The focal loss beats online hard example mining in this setting: 36.0 AP against 32.8 AP for the best OHEM variant on the same ResNet-101 backbone (Section 5.1, Table 1d).

## Limits

The loss is introduced for binary classification of candidate object locations in dense one-stage object detection, trained on COCO with the RetinaNet detector; the multi-class extension is stated to be straightforward but not written out in the paper (Section 3, footnote 1). The focusing parameter and the balance weight of the experiments are settings that worked there, and the paper says the exact form of the loss is not crucial; the comparisons with cross-entropy and OHEM are measurements on RetinaNet, not theorems. The prior of 0.01 on the foreground probability is a change of model initialization, not of the loss (Section 3.3).
