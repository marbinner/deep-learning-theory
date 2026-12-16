---
type: paper
title: "Mind the Gap: Understanding the Modality Gap in Multi-modal Contrastive Representation Learning"
authors: [Weixin Liang, Yuhui Zhang, Yongchan Kwon, Serena Yeung, James Zou]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2203.02053"
summary: "Shows that multimodal contrastive models place image and text embeddings in separate regions of the shared space, explains the gap by the cone effect at initialization and the contrastive objective, and links it to performance and fairness."
review: draft
---

## What it shows

- Reports the **modality gap**: the image and text embeddings of multimodal contrastive models such as CLIP lie in two separate regions of the shared embedding space, across modalities and architectures, and even with random weights (Section 1, Figure 1).
- Attributes the gap at initialization to the cone effect: each nonlinear layer of a deep network concentrates embeddings in a narrow cone with high probability (Theorem 1, Section 3), different random initializations create different cones (Figure 2(c), Section 2.3), and most of the variance of an intermediate unit comes from the random initialization (Theorem 2, Section 3).
- Shows that contrastive learning preserves the gap: shifting the embeddings of CLIP on 5,000 MSCOCO Caption validation pairs to close the gap raises the contrastive loss at the learned temperature $\tau = 1/100$, the original gap is a global minimum of the loss landscape, the repulsive structure and local minimum gradually disappear as temperature increases, and fine-tuning CLIP at higher temperatures significantly reduces or closes the gap (Section 4.2, Figure 3).
- Reproduces the temperature-dependent repulsive landscape in a six-pair simulation with two mismatched pairs, while removing the mismatch removes the repulsive structure (Section 4.3, Appendix A).
- Trains two CLIP models from scratch on MSCOCO Caption, one with random initialization and one with the initial modality gap removed by an orthogonal transformation of the text embeddings: the gap of the unamended model grows from $1.1891 \pm 0.0017$ to $1.2991 \pm 0.0389$ and that of the amended model from $0.0388 \pm 0.0351$ to $0.7457 \pm 0.0633$, so both initialization and optimization contribute to the final gap (Section 4.4).
- Shifting embeddings to change the gap changes downstream zero-shot top-1 accuracy on CIFAR-10, CIFAR-100, EuroSAT, SVHN and HatefulMemes in opposite directions by dataset, and increasing the gap from $0.82$ to $0.97$ lowers denigration bias for all races on FairFace at a minor accuracy cost (Section 5, Tables 1 and 2).

> [!notation]
> - $\tau$ — the temperature of the contrastive loss: CLIP's learned final value is $\tau = 1/100$.
> - $\Delta_{\mathrm{gap}}$ — the modality gap vector: the difference between the mean image embedding and the mean text embedding of a set of pairs.

## Limits

- The gap and its consequences are measured on CLIP (and a few other pretrained models) on MSCOCO Caption, CIFAR-10, CIFAR-100, EuroSAT, SVHN, HatefulMemes and FairFace; the source says its goal is not to propose a method to close the gap.
- The theoretical cone-effect theorems are for random Gaussian weights and biases with ReLU nonlinearities on an MLP; the source measures the cone effect on ResNet and transformer encoders but does not prove the theorems for those architectures (Sections 2.2, 3 and Appendix D).
- The loss-landscape experiment shifts embeddings by hand rather than retraining, and the mismatched-pair explanation is a simulation with two mismatched pairs; the source says how far real data misalignment shapes the gap is left to future work (Sections 4.2 to 4.3).
- The two models trained from scratch use a CLIP architecture on MSCOCO Caption with batch size 64 and temperature $\tau = 1/100$, with three random seeds; the source does not show that the 57% ratio of the final gap transfers to larger data or other objectives (Section 4.4).
