---
type: paper
title: "Understanding Collapse in Non-Contrastive Siamese Representation Learning"
authors: ["Alexander C. Li", "Alexei A. Efros", "Deepak Pathak"]
year: 2022
venue: "Computer Vision – ECCV 2022, Lecture Notes in Computer Science"
doi: 10.1007/978-3-031-19821-2_28
arxiv: "2209.15007"
summary: "In its experiments SimSiam undergoes partial dimensional collapse when the model is small relative to the dataset, which the source reads as the capacity-to-complexity ratio deciding it; continual training prevents the collapse."
review: draft
---

## What it shows

- SimSiam with ResNet-18 or ResNet-34 on ImageNet suffers a large drop in linear-probe accuracy relative to ResNet-50 (Section 3, Figure 1), and accuracy peaks at 5% (ResNet-18) or 10% (ResNet-34) of ImageNet and falls after, while no plotted loss shows the peak: the in-distribution loss increases and the full training and validation losses decrease as the dataset grows (Section 3.2, Figure 2).
- The drop is partial dimensional collapse: the singular values of the representation matrix, computed by PCA over the training set, lose their tail as the training set grows, and collapse includes dimensions that covary with others while still varying (type 2) (Section 3.4, Figure 3).
- A linear model fit to the full training-set loss and the area under the cumulative-explained-variance curve predicts linear-probe accuracy across 22 SimSiam models with $R^2 = 0.95$, while either feature alone predicts it poorly (Section 3.5, Figure 4).
- Single-pass (continual) training eliminates the collapse in small models and restores validation accuracy by 14.5 (ResNet-18) and 32.5 (ResNet-34) percentage points over multiple passes; a hybrid of the two reaches 48.3% with ResNet-18 (Section 4, Table 2). Continual training does not help BYOL or MoCo-v3: their singular-value spectra do not collapse, which the source reads as the exponential moving average of BYOL preventing collapse outside the standard ResNet-50 ImageNet benchmark (Section 4.1, Figure 6).
- Model capacity in SimSiam corresponds more to width than to depth or parameter count (Section 3.3, Table 1).

## Limits

- The study is empirical and about SimSiam, the method whose target is a copy of its online network; it has no theory, and its account of why the moving average helps BYOL is a reading of the singular-value plots.
- The collapse metric is the area under the cumulative explained variance of the representation's singular values, measured on the training set; whether it measures the loss of *informative* directions is not established, only its correlation with linear-probe accuracy.
- The results are on ImageNet subsets and Places365 with ResNets, one augmentation recipe, and its SimSiam models are trained for 500k gradient steps (100 epochs at 100% ImageNet, batch size 256). SimSiam on vision transformers reaches only 6–10% linear-probe accuracy under the paper's hyperparameters, which the source cannot attribute (Appendix 0.A.4).