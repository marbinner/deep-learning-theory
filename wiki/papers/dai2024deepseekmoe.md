---
type: paper
title: "DeepSeekMoE: Towards Ultimate Expert Specialization in Mixture-of-Experts Language Models"
authors: [Damai Dai, Chengqi Deng, Chenggang Zhao, R. X. Xu, Huazuo Gao, Deli Chen, Jiashi Li, Wangding Zeng, Xingkai Yu, Y. Wu, Zhenda Xie, Y. K. Li, Panpan Huang, Fuli Luo, Chong Ruan, Zhifang Sui, Wenfeng Liang]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), 2024"
arxiv: "2401.06066"
doi: "10.18653/v1/2024.acl-long.70"
summary: Introduces the DeepSeekMoE architecture, with fine-grained expert segmentation and shared expert isolation, and scales it from a 2B validation model to a 16B model trained on 2T tokens.
review: draft
---

## What it shows

- Proposes DeepSeekMoE with two strategies: fine-grained expert segmentation, which splits each expert feed-forward network into smaller experts by reducing its intermediate width and activates as many more experts, and shared expert isolation, which reserves some experts that every token uses; expert parameters and computation stay the same (Sections 3.1–3.2, Equations 6–11).
- Adds an expert-level balance loss and a device-level balance loss against routing collapse and computation bottlenecks (Section 3.3, Equations 12–17).
- Validates the architecture at 2B parameters: 9 layers, hidden dimension 1280, 10 attention heads of dimension 128, every feed-forward network replaced by a mixture of experts, 2.0B total and 0.3B activated parameters, trained on 100B tokens; DeepSeekMoE 2B matches GShard 2.9B (Table 2) and nearly reaches Dense×16, a dense model with 16 times the standard feed-forward parameters (Table 2, Section 4.3).
- Ablates the granularity and the number of shared experts at fixed total and activated parameters: segmenting each expert into 2 or 4 improves the benchmarks, and 1, 2 and 4 shared experts give Pile losses of 1.808, 1.806 and 1.811; the scaling model keeps a ratio of one shared to three activated routed experts (Section 4.4).
- Scales to DeepSeekMoE 16B: 28 layers, hidden dimension 2048, 16 attention heads of dimension 128, 2 shared and 64 routed experts each a quarter of a standard feed-forward network, 6 of the 64 routed experts active for each token, 16.4B total and 2.8B activated parameters, trained on 2T tokens; it is comparable with DeepSeek 7B, a 6.9B dense model trained on the same corpus, at 40.5% of the computation, and with LLaMA2 7B (Tables 3–4, Section 5).
- Reports a preliminary 145B model that outperforms GShard 137B and is comparable with DeepSeek 67B at 28.5% of the computation (Section 7).
- Supervised fine-tuning of DeepSeekMoE 16B on 1.4M examples for 8 epochs gives DeepSeekMoE Chat 16B, comparable with DeepSeek Chat 7B and LLaMA2 SFT 7B (Section 6).

## Limits

- The comparison with LLaMA2 7B uses two different tokenizers, so the language-modelling comparison is in bits per byte and not in loss (Section 5.1.3).
- The paper reports that DeepSeekMoE 16B is weaker on multiple-choice tasks than on the others and attributes this to its about 0.5B attention parameters, against 2.5B in DeepSeek 7B (Section 5.2.1).
- The 145B results are preliminary: the paper calls the scaling an ongoing effort and reports them in Section 7.
