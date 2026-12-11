---
type: paper
title: "On the Design of Qwen3.8-Next Architecture: Evaluation, Efficiency, and Training Stability"
authors: [Zihan Qiu, Zekun Wang, Xiao Li, Yanpeng Li, Yang Xu, Yixuan Wang, Huaqing Zhang, Rui Men, Bochao Mao, Chengruidong Zhang, Fan Zhou, Hao Luo, Haofeng Huang, Haoran Lian, Haoyan Huang, Hongqing Chen, Jianwei Zhang, Jing Xu, Junjie Wang, Langshi Chen, Liangyu Wang, Linlang Jiang, Man Yuan, Minmin Sun, Peng Jin, Siqi Zhang, Siyu Wang, Xingzhang Ren, Yakai Wang, Yi Zhang, Yiming Dong, Yizhong Cao, Yubo Ma, Yunfei Mao, Bo Zheng, Dayiheng Liu]
year: 2026
venue: "arXiv preprint"
arxiv: "2608.30320"
summary: The design report of the Qwen3.8-Next architecture, with a hybrid of Gated DeltaNet and sparse attention, a gated residual stream, an n-gram embedding layer and the Muon optimizer.
review: draft
---

## What it shows

- Qwen3.8-Flash-Next is a sparse mixture-of-experts model with 125B parameters, 6B activated per token, and 51B more in n-gram embedding tables held off the accelerator.
- Token mixing is a layer-wise hybrid: one full-attention layer in every four, with the other three using Gated DeltaNet, a linear attention whose matrix-valued state is decayed by a data-dependent scalar and updated by the delta rule; at continued-pretraining time the full-attention layers are replaced by Qwen Sparse Attention, which scores the context at micro-block granularity with a compressed indexer.
- The residual stream is widened to four branches and read through an elementwise gate, the Gated Residual; the branch-mixing operator is dropped, and the read and write are predicted from the residual state.
- A single n-gram embedding layer, with multi-head hashing and a contextual gate, adds capacity outside the backbone and its tables are prefetched from host memory.
- Muon is applied to the two-dimensional weights that act as linear maps, and AdamW to the input embeddings, the output head, the MoE router and the low-rank projections of the Gated Residual; the n-gram embedding table runs on Adam with weight decay disabled.
- The architecture and the optimizer shift the optimal learning rate and batch size upwards and make batch-size warmup unnecessary, and the recipe stays stable under a learning rate four times the optimum.

## Limits

- The report is about Qwen3.8-Flash-Next and gives its numbers; it also compares them with those of Qwen3.8-27B and Qwen3.7-Plus (Table 11), and its ablations use 25B-A3B and 35B-A3B models. It does not mention Qwen4-35B-A3B.
- It reports its ablations on 25B-A3B and 28-layer models trained for 400B or 560B tokens, and gives the token counts of the continued-pretraining stages; it does not give the pre-training corpus or the total number of pre-training tokens of the final model, and describes no post-training method.
