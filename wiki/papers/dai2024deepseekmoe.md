---
type: paper
title: "DeepSeekMoE: Towards Ultimate Expert Specialization in Mixture-of-Experts Language Models"
authors: [Damai Dai, Chengqi Deng, Chenggang Zhao, R. X. Xu, Huazuo Gao, Deli Chen, Jiashi Li, Wangding Zeng, Xingkai Yu, Y. Wu, Zhenda Xie, Y. K. Li, Panpan Huang, Fuli Luo, Chong Ruan, Zhifang Sui, Wenfeng Liang]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pp. 1280-1297"
arxiv: "2401.06066"
doi: 10.18653/v1/2024.acl-long.70
summary: Introduces DeepSeekMoE, a mixture-of-experts architecture with fine-grained experts and shared experts that every token uses, and compares it with GShard and dense models at 2B, 16B and 145B parameters.
review: draft
---

## What it shows

- Defines fine-grained expert segmentation: each expert feed-forward network is split into `m` smaller experts with `1/m` of its intermediate hidden dimension, and each token is routed to `mK` of the `mN` experts instead of `K` of the `N` (Section 3.1, Eqs. (6)–(8)).
- Defines shared expert isolation: `K_s` experts are assigned deterministically to every token regardless of the router, and the number of activated routed experts falls by `K_s` so that the computation is unchanged (Section 3.2, Eqs. (9)–(11)).
- Adds an expert-level balance loss and a device-level balance loss against routing collapse and computational bottlenecks across devices (Section 3.3, Eqs. (12)–(17)).
- Reports that at about 2B total parameters and 100B training tokens DeepSeekMoE 2B, with 1 shared expert and 63 routed experts of which 7 are activated, outperforms GShard 2B and matches GShard 2.9B, which has 1.5 times the expert parameters and computation, and nearly approaches a dense model with 16 times the feed-forward parameters (Tables 1–2).
- Reports that DeepSeekMoE 16B, with 28 layers, a hidden dimension of 2048, 2 shared experts and 64 routed experts of which 6 are activated, trained on 2T tokens, matches DeepSeek 7B and LLaMA2 7B with about 40% of their computation (Section 5, Tables 3–4).
- Reports a preliminary DeepSeekMoE 145B, trained on 245B tokens, that outperforms GShard 137B and matches DeepSeek 67B with 28.5% of the computation (Section 7, Table 6).
- Reports ablations that finer expert segmentation improves overall benchmark performance at a fixed number of total and activated parameters, and that 1, 2 and 4 shared experts give Pile losses of 1.808, 1.806 and 1.811, so that the ratio of shared to activated routed experts is kept at 1:3 when scaling up (Section 4.4, Figure 3).
- Reports that disabling the shared expert and activating one more routed expert raises the Pile loss of DeepSeekMoE 2B from 1.808 to 2.414, and that DeepSeekMoE is more sensitive than GShard$\times 1.5$, the baseline with the same Pile loss when no experts are disabled, to disabling its top routed experts (Section 4.5, Figure 4).

## Limits

The evidence is training runs at the sizes reported, not a theorem: the paper proves nothing about why the two strategies help, and its account of the gain is a comparison of trained models. The 145B model is an initial study on 245B tokens, not a fully trained model (Section 7). The paper reports limitations of its own: DeepSeekMoE 16B falls behind DeepSeek 7B on multiple-choice benchmarks, which the paper attributes to its smaller number of attention parameters (Section 5.2.1), and finer segmentation than 0.25 of a standard feed-forward network is not used at 16B because excessively small experts would reduce computational efficiency (Section 5.1.2).
