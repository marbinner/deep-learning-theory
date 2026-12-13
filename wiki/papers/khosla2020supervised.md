---
type: paper
title: "Supervised Contrastive Learning"
authors: [Prannay Khosla, Piotr Teterwak, Chen Wang, Aaron Sarna, Yonglong Tian, Phillip Isola, Aaron Maschinot, Ce Liu, Dilip Krishnan]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020), pp. 18661-18673"
arxiv: "2004.11362"
summary: Proposes the supervised contrastive (SupCon) loss, which trains an encoder so that embeddings of the same class cluster together and embeddings of different classes move apart, and reports 78.7% top-1 accuracy on ImageNet with ResNet-50.
review: draft
---

## What it shows

- States the supervised contrastive loss on a multiviewed batch: for every anchor, the average over its positives of the negative log of the softmax that the temperature-scaled inner products of the anchor with the other examples define (Section 3.2.2, Equation 2).
- Analyzes the two ways of generalizing the self-supervised contrastive loss to labels — the summation over positives outside the logarithm (Eq. 2) and inside it (Eq. 3) — and shows the first form performs better: 78.7% against 67.4% top-1 on ImageNet with ResNet-50 at batch size 6144 (Table 1, Section 3.2.2).
- Shows that the loss generalizes the triplet and N-pair losses: the triplet loss is a special case when one positive and one negative are used, and with one positive and many negatives the SupCon loss is the N-pair loss (Section 3.2.3; Supplementary Sections 8 and 9).
- Derives the gradient of the loss and shows it has an implicit hard positive/negative mining structure, which removes the need for explicit hard mining (Section 3.2.2; Supplementary Sections 6 and 7).
- Trains ResNet-50 with the loss on CIFAR-10, CIFAR-100 and ImageNet, and ResNet-101 and ResNet-200 on ImageNet, reaching 78.7% top-1 on ImageNet with ResNet-50 (Section 4.1, Table 3) and 81.4% with ResNet-200, above the cross-entropy baselines.
- Reports that the loss is more stable than cross-entropy to hyperparameters: augmentations, optimizers and learning rates (Section 4.3, Figure 4a); for batch size it reports higher top-1 accuracy at every batch size, not stability (Section 4.3, Figure 4b).
- Uses a temperature of 0.1 in all experiments, and shows the temperature trades off smoothness of the gradients against hard positive/negative mining (Section 4.5; Supplementary Section 10).
- Trains in two stages: the encoder is pretrained with the SupCon loss, then a linear classifier is trained on the frozen representations with cross-entropy (Section 3; Section 4.5, where the classifier step is called optional and needed only to compute top-1 accuracy).

## Limits

- The comparison of the two loss formulations is empirical, and the source says the reason for the gap of the "in" variant is a conjecture about the gradient structure (Section 3.2.2).
- The derivation of the hard-mining property is for the unnormalized representation and assumes normalized embeddings; the temperature choice is empirical (Supplementary Sections 7 and 10).
- The loss is evaluated on image classification benchmarks; no other modality is tested.