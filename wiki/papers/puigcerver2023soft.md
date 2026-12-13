---
type: paper
title: "From Sparse to Soft Mixtures of Experts"
authors: [Joan Puigcerver, Carlos Riquelme, Basil Mustafa, Neil Houlsby]
year: 2024
venue: International Conference on Learning Representations (ICLR 2024)
arxiv: "2308.00951"
summary: Introduces Soft MoE, a fully differentiable mixture-of-experts layer that fills each slot with a learned weighted average of all tokens and sends it to one expert, instead of routing individual tokens.
review: draft
---

## What it shows

- Introduces [[Soft MoE]]: each slot is a convex combination of all the input tokens, with dispatch weights from a softmax over the tokens, and each expert processes a block of slots (Section 2.1, Eqs. (1)–(2)).
- Shows that the layer is fully differentiable, has no token dropping and no expert imbalance, and costs time in the number of slots rather than in the number of experts (Section 2.2).
- Reports that on JFT-4B pretraining and ImageNet evaluation Soft MoE dominates dense ViTs and sparse MoEs with token-choice and expert-choice routing on the training-cost Pareto frontier (Section 3.3, Figure 3), and dense ViTs on the inference-cost frontier, for example Soft MoE B/16 matching ViT H/14 with 5.5 times the parameters and 5.7 times faster inference (Section 3.4, Table 1).
- Reports in ablations that learned dispatch and combine weights each help, and that dispatch mixing matters slightly more than combine mixing (Section 3.6, Table 2).

## Limits

- The experiments are image classification on JFT-4B, contrastive learning on WebLI, and a further contrastive experiment on LAION-400M (Appendix F.1), with Vision Transformer backbones (Sections 3 and 4); the paper reports no language-model experiment.
- The paper states that Soft MoE is difficult to use in autoregressive decoders, because causality between past and future tokens has to be preserved during training, although causal masks used in attention layers could be used with care (Section 6).
- The paper states that one slot per expert tends to be the best choice, so a large number of experts increases memory (Section 6).
