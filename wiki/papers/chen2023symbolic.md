---
type: paper
title: "Symbolic Discovery of Optimization Algorithms"
authors: [Xiangning Chen, Chen Liang, Da Huang, Esteban Real, Kaiyuan Wang, Yao Liu, Hieu Pham, Xuanyi Dong, Thang Luong, Cho-Jui Hsieh, Yifeng Lu, Quoc V. Le]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2302.06675"
doi: 10.52202/075280-2140
summary: Formulates algorithm discovery as program search and applies it to optimizer design, discovering Lion, a momentum optimizer whose update is the sign of an interpolated momentum, and comparing it with AdamW and Adafactor across tasks.
review: draft
---

## What it shows

- Formulates the discovery of optimization algorithms as an evolutionary program search over a symbolic search space of imperative programs over arrays, with warm-start, abstract execution to prune errors and duplicates, funnel selection on meta-validation tasks and manual simplification (Sections 2 and 2.3).
- Introduces [[Lion]], short for EvoLved Sign Momentum, the optimizer that survives this search after simplification: it tracks one momentum, interpolates the current gradient with the momentum before the step, and takes the sign of the interpolation as the update, with decoupled weight decay (Section 3.1 and Algorithm 2).
- Reports that the two interpolation rates are both needed: an ablation with a single moving average and the sign of it performs worse than five adaptive baselines on ImageNet (Section 4.6 and Table 7).
- Reports that Lion needs a learning rate 3-10x smaller than AdamW and a weight decay 3-10x larger to keep the same effective weight decay, because the sign update usually has a larger norm than those of SGD and adaptive methods; the source compares the $\pm 1$ sign update with the weight-decay term omitted (Section 5).
- Reports that Lion's advantage over AdamW grows with the batch size: on ViT-B/16 trained on ImageNet the optimal batch size is 4,096 for Lion against 256 for AdamW, and at a batch size of 32K Lion gains 2.5% over AdamW (Section 4.6 and Figure 8).
- Reports that on image classification, vision-language contrastive learning and diffusion models Lion beats AdamW or Adafactor, that on language modeling and fine-tuning it performs similarly to or better than Adam, with up to 5x pre-training compute saved on JFT for ViT on ImageNet and 88.3% zero-shot ImageNet accuracy for BASIC-L (Sections 4.1 to 4.4 and 6).
- Reports that Lion converges to flatter regions of the loss landscape than AdamW on ViT-B/16 trained on ImageNet, measured by the average training loss under Gaussian perturbations (Appendix G and Table 10).
- Reports that Lion is deployed in production systems such as Google's search ads CTR model, and that its implementation is public (Abstract, footnote 11).

## Limits

- The search is biased towards first-order methods: the search space lacks the functions needed to build second-order algorithms, and the simplification of a discovered program needs manual intervention (Section 6).
- The differences between Lion, AdamW and momentum SGD are small on ResNet image classification, the gain shrinks under strong augmentations, and on several large, high-quality datasets (the Imagen base text-to-image model, autoregressive language modeling on a large internal corpus, masked language modeling on C4) Lion performs similarly to AdamW; at a batch size below 64 it is likely to perform no better than AdamW (Section 6).
- The comparisons are experiments on particular models, datasets and hyperparameters; the paper gives no convergence theorem for Lion.