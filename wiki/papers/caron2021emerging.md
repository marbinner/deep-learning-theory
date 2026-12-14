---
type: paper
title: "Emerging Properties in Self-Supervised Vision Transformers"
authors: [Mathilde Caron, Hugo Touvron, Ishan Misra, Hervé Jégou, Julien Mairal, Piotr Bojanowski, Armand Joulin]
year: 2021
venue: "2021 IEEE/CVF International Conference on Computer Vision (ICCV)"
arxiv: "2104.14294"
doi: 10.1109/ICCV48922.2021.00951
summary: Introduces DINO, self-distillation with no labels where a student predicts the output of a momentum teacher, and reports that its ViT features carry semantic segmentation and reach 78.2% top-1 on ImageNet linear evaluation with ViT-B/16.
review: draft
---

## What it shows

- Introduces DINO, self-distillation with no labels: a student network predicts a temperature-softmaxed output of a teacher network built as an exponential moving average of the student, with the teacher center and sharpened to avoid collapse (Sections 2 and 3; [[DINO ViT-B-16]]).
- Observes that self-supervised ViT features contain explicit information about the semantic segmentation of an image, measured on the DAVIS-2017 video instance segmentation benchmark without finetuning (Section 4.2.2); the abstract claims this information does not emerge as clearly with supervised ViTs nor with convnets (Abstract, Section 1).
- Reports that the features are excellent k-NN classifiers: 74.5% top-1 on ImageNet with a small ViT (ViT-S/16), against 78.2% and 76.1% for ViT-B/16 with linear and k-NN evaluation (Table 2).
- Reports that DINO with ViT reaches 80.1% top-1 on ImageNet in linear evaluation with ViT-B/8 and 78.2% with ViT-B/16 (Abstract, Table 2), and that training DINO with ViT takes two 8-GPU servers over 3 days (Section 1).
- Ablates the momentum encoder, multi-crop training and small patches: the momentum encoder with multi-crop and the cross-entropy loss is the best combination, and without momentum the framework does not work (Section 5.1, Table 7).

## Limits

- The k-NN and linear evaluations are of the frozen backbone features only; the projection head is discarded for downstream tasks (Section 3.1).
- The parameter counts of Table 1 exclude the projection head (Table 1 caption); the `facebookresearch/dino` repository offers both a backbone-only file and a full checkpoint containing the backbone and projection-head weights of both student and teacher networks, while the Hugging Face `facebook/dino-vitb16` checkpoint is backbone-only.
- The paper compares against self-supervised methods run with the same architectures (ResNet-50, ViT-small); it does not claim an architecture advantage over supervised pretraining on its own, and the supervised comparison of Table 6 finetunes with the protocol of Touvron et al. (Section 4.2.3).