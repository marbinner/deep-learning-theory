---
type: paper
title: "Drawing Early-Bird Tickets: Towards More Efficient Training of Deep Networks"
authors: [Haoran You, Chaojian Li, Pengfei Xu, Yonggan Fu, Yue Wang, Xiaohan Chen, Richard G. Baraniuk, Zhangyang Wang, Yingyan Celine Lin]
year: 2020
venue: International Conference on Learning Representations (ICLR) 2020
arxiv: "1909.11957"
summary: Finds that channel-pruned subnetworks drawn early in training (early-bird tickets) retrain to comparable or better accuracy when they keep the early weights, and proposes mask distance to detect them.
review: draft
---

## What it shows

- Introduces early-bird tickets: subnetworks masked and drawn at an early training step, much earlier than the final epoch, and retrained from the weights at that step rather than from initialization (Section 3 and Section 4.2).
- Reports that on VGG16 and PreResNet101 for CIFAR-10 and CIFAR-100, channel-pruned tickets drawn as early as epoch 20 of 160 retrain to strong accuracy, that early tickets can outperform tickets drawn after full training, and that some outperform the unpruned network (Section 3.1 and Figure 1).
- Reports that larger initial learning rates make early-bird tickets emerge earlier, and that 8-bit low-precision training during the search still yields early-bird tickets (Section 3.2, Table 1 and Figure 2).
- Defines the distance between two ticket masks as the Hamming distance between their binary channel masks, built from batch-normalization scaling factors; reports that masks change rapidly at first and mildly after about 10 epochs, and selects a ticket when the last five consecutive mask distances are below a threshold (default 0.1) (Section 3.3 and Section 4.2).
- Reports training FLOPs and energy savings of its early-bird training scheme and reports that on ImageNet with ResNet18 and ResNet50 and a pruning ratio of 30%, all compared methods, including early-bird training, have top-1 accuracy below the unpruned network (Section 4.3 and Table 3).

## Limits

The pruning is structured channel pruning based on batch-normalization scaling factors rather than unstructured magnitude pruning. The tickets inherit the weights of the early epoch and are therefore not winning tickets from initialization. The experiments are image classification, and the paper gives no guarantee that mask distance selects a matching subnetwork in another architecture or at another pruning ratio; it reports that high pruning ratios harm the tickets.
