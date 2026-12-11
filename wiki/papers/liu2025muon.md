---
type: paper
title: "Muon is Scalable for LLM Training"
authors: ["Jingyuan Liu", "Jianlin Su", "Xingcheng Yao", "Zhejun Jiang", "Guokun Lai", "Yulun Du", "Yidao Qin", "Weixin Xu", "Enzhe Lu", "Junjie Yan", "Yanru Chen", "Huabin Zheng", "Yibo Liu", "Shaowei Liu", "Bohong Yin", "Weiran He", "Han Zhu", "Yuzhi Wang", "Jianzhou Wang", "Mengnan Dong", "Zheng Zhang", "Yongsheng Kang", "Hao Zhang", "Xinran Xu", "Yutao Zhang", "Yuxin Wu", "Xinyu Zhou", "Zhilin Yang"]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.16982"
summary: Scales the Muon optimizer to large language models by adding decoupled weight decay and a per-matrix update scaling, and trains the 3B/16B mixture-of-experts model Moonlight with it.
review: draft
---

## What it shows

- States Muon's update rule, which it attributes to [[jordan2024muon]]: the momentum of the gradient is orthogonalized approximately by a Newton-Schulz iteration and the parameters step along the result, with the orthogonalization written as the product of the two orthogonal factors of the singular value decomposition of the momentum (Section 2.1).
- States the Newton-Schulz iteration that approximately computes it, which starts from the momentum scaled to unit Frobenius norm and applies, at each step, a quintic polynomial with coefficients 3.4445, -4.7750 and 2.0315 (Section 2.1).
- Finds that Muon's update root mean square depends on the shape of the parameter, being the inverse square root of the larger dimension for a full-rank matrix; it scales each matrix's update by the square root of that dimension to cancel the dependence, and by 0.2 to match the update root mean square of AdamW (Lemma 1 and Section 2.2).
- Adds decoupled weight decay to Muon, and reports that vanilla Muon's weights grew too large over a long run while Muon with weight decay reached a lower validation loss than both vanilla Muon and AdamW in the over-trained regime (Section 2.2).
- Reports a scaling law in which Muon is about twice as compute-efficient as AdamW, and trains Moonlight, a 3B/16B-parameter mixture-of-experts model, on 5.7T tokens with Muon (Abstract and Section 3).
- Uses one momentum buffer, half the optimizer memory of AdamW, and a momentum of 0.95 with five Newton-Schulz steps (Sections 2.2 and 2.3).

## Limits

- The scaling law and the Moonlight results are the authors' own runs, and the paper reports no independent replication.
- The weight decay is a change to the optimizer that the original does not have, and the per-parameter update scaling agrees with the original implementation's scaling by the square root of the larger of one and the ratio of the matrix's two dimensions, up to a global factor when all matrices have the same second dimension; the paper reports that both are needed to scale it, not that the original form fails at small scale.
