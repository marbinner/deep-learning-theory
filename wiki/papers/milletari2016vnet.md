---
type: paper
title: "V-Net: Fully Convolutional Neural Networks for Volumetric Medical Image Segmentation"
authors: [Fausto Milletari, Nassir Navab, Seyed-Ahmad Ahmadi]
year: 2016
venue: "2016 Fourth International Conference on 3D Vision (3DV), pp. 565-571"
arxiv: "1606.04797"
doi: 10.1109/3DV.2016.79
summary: The paper that introduces the V-Net, a fully convolutional 3D network for prostate MRI segmentation, and the Dice loss, its objective built from the Dice overlap coefficient of prediction and annotation.
review: draft
---

## What it shows

- The paper introduces the Dice loss layer, a training objective built from the Dice coefficient between the predicted and the ground-truth binary volumes of a segmentation, which it maximizes during training in place of a re-weighted multinomial logistic loss (Section 3, where the coefficient is written `D`).
- On the PROMISE2012 challenge data, V-Net trained with the Dice-based loss reaches an average Dice of $0.869 \pm 0.033$ against $0.739 \pm 0.088$ for the same network trained with the multinomial logistic loss (Table 2).

## Limits

- The loss is stated and compared on one task, binary segmentation of prostate MRI volumes, and the paper reports no other dataset.
- The Dice coefficient itself is not introduced as new here; it is a quantity of the segmentation literature, and the paper says it aims to maximise an existing coefficient.
