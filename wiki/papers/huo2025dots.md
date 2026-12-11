---
type: paper
title: "dots.llm1 Technical Report"
authors: ["Bi Huo", "Bin Tu", "Cheng Qin", "Da Zheng", "Debing Zhang", "Dongjie Zhang", "En Li", "Fu Guo", "Jian Yao", "Jie Lou", "Junfeng Tian", "Li Hu", "Ran Zhu", "Shengdong Chen", "Shuo Liu", "Su Guang", "Te Wo", "Weijun Zhang", "Xiaoming Shi", "Xinxin Peng", "Xing Wu", "Yawen Liu", "Yuqiu Ji", "Ze Wen", "Zhenhai Liu", "Zichao Li", "Zilong Liao"]
year: 2025
venue: "arXiv preprint, arXiv:2506.05767"
arxiv: "2506.05767"
summary: "The technical report of dots.llm1, a 142B-parameter mixture-of-experts language model with 14B activated per token, pretrained on 11.2T tokens and fine-tuned on about 400K instructions."
review: draft
---

## What it shows

- Presents dots.llm1, a decoder-only mixture-of-experts language model with 142B total parameters of which 14B are activated for each token, pretrained on 11.2T tokens (Abstract, Section 1, Section 2).
- Describes the architecture: 62 layers, vanilla multi-head attention with RMSNorm on the query and key projections, and a DeepSeekMoE-style layer of 128 routed experts and 2 shared experts, with the top 6 routed experts selected for each token and each expert a two-layer SwiGLU feed-forward network (Section 2, Appendix B Table 6).
- Reports the pretraining hyper-parameters: AdamW with weight decay 0.1, gradient clipping at 1.0, initialization with standard deviation 0.006, a warmup-stable-decay schedule with 4,000 warmup steps and a peak learning rate of $3\times 10^{-4}$, and a batch size raised from 64M to 96M and then 128M tokens (Section 4.2, Appendix B Table 6).
- Reports a three-stage data-processing pipeline and that pretraining keeps a 1:1 ratio of Chinese to English data and uses no synthetic data (Section 4.1, Appendix C).
- Reports post-training by supervised fine-tuning on about 400K instruction instances for 2 epochs followed by rejection-sampling fine-tuning, and a context extension from 8K to 32K on 128B tokens (Section 4.3, Section 5.1).

## Limits

- The report is the technical report of a released model, not a theory paper: it states configurations and empirical benchmark results and proves no theorem.
- The numbers describe its own training runs; the report does not give the head dimension, the normalization placement, the residual connection or the training precision.
- The benchmark comparisons are made within the authors' internal evaluation framework, as the report says of Table 5; Table 2 says only that all models were evaluated under identical conditions.
