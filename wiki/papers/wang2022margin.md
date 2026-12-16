---
type: paper
title: "Margin Calibration for Long-Tailed Visual Recognition"
authors: [Yidong Wang, Bowen Zhang, Wenxin Hou, Zhen Wu, Jindong Wang, Takahiro Shinozaki]
year: 2022
venue: "Asian Conference on Machine Learning (ACML) 2022"
arxiv: "2112.07225"
summary: Observes that average class margins and logits decrease from head to tail classes in long-tailed visual recognition and calibrates per-class margins to improve tail-class accuracy.
review: draft
---

## What it shows

- Section 3.2 defines the geometric margin $d_j$ of a class and reports the empirical ordering that average margins and logits decrease with class sample count after standard training.
- Proposes MARC, a class-specific affine calibration of margins with $2K$ learnable parameters, and reports improved tail-class accuracy on CIFAR-LT, ImageNet-LT, Places-LT and iNaturalist-LT, and more balanced margins and logits on CIFAR-100-LT and ImageNet-LT.
- Reports that margin calibration raises tail-class performance on CIFAR-100-LT while leaving head-class accuracy not severely affected.

## Limits

- The ordering of average margins with class frequency is an empirical observation on benchmark long-tailed datasets, not a theorem, and the paper does not test which statistic of the per-class margin distribution predicts error across controlled changes in frequency.
- The experiments fix standard training and then calibrate the classifier head; they do not report a frequency sweep that holds the class-conditional input distributions fixed.
- The margin studied is the average geometric margin per class, not the full distribution of per-example margins.
