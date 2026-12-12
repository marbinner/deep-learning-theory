---
type: paper
title: "Qwen Technical Report"
authors: ["Jinze Bai", "Shuai Bai", "Yunfei Chu", "Zeyu Cui", "Kai Dang", "Xiaodong Deng", "Yang Fan", "Wenbin Ge", "Yu Han", "Fei Huang", "Binyuan Hui", "Luo Ji", "Mei Li", "Junyang Lin", "Runji Lin", "Dayiheng Liu", "Gao Liu", "Chengqiang Lu", "Keming Lu", "Jianxin Ma", "Rui Men", "Xingzhang Ren", "Xuancheng Ren", "Chuanqi Tan", "Sinan Tan", "Jianhong Tu", "Peng Wang", "Shijie Wang", "Wei Wang", "Shengguang Wu", "Benfeng Xu", "Jin Xu", "An Yang", "Hao Yang", "Jian Yang", "Shusheng Yang", "Yang Yao", "Bowen Yu", "Hongyi Yuan", "Zheng Yuan", "Jianwei Zhang", "Xingxuan Zhang", "Yichang Zhang", "Zhenru Zhang", "Chang Zhou", "Jingren Zhou", "Xiaohuan Zhou", "Tianhang Zhu"]
year: 2023
venue: "arXiv preprint"
arxiv: "2309.16609"
summary: "The technical report of Qwen, the first series of the Qwen team of Alibaba Group: base language models of 1.8, 7 and 14 billion parameters pretrained on up to three trillion tokens of text and code, aligned with SFT and RLHF."
review: draft
---

## What it shows

- Describes the architecture of the Qwen series, of which [[Qwen-7B]] is the 7-billion-parameter model: a LLaMA-style modified Transformer with untied embeddings, [[RoPE]] with the inverse frequency matrix in FP32, biases kept in the QKV layer of attention, pre-normalization with [[RMSNorm]] in place of layer normalization, and the [[SwiGLU]] activation with the feed-forward width reduced to $\frac{8}{3}$ of the hidden size (Section 2.3). Table 1 gives the 7B model hidden size 4096, 32 heads, 32 layers, a peak learning rate of $3.0\times 10^{-4}$, a batch of 4M tokens and 2.4T training tokens.
- Describes the pre-training of the series (Sections 2.1, 2.2, 2.4): a corpus of up to 3 trillion tokens of multilingual text and code filtered for quality, a BPE vocabulary of about 152K tokens built from cl100k_base, next-token prediction over a context of 2048 tokens, [[AdamW]] with its momentum parameters set to 0.9 and 0.95 and its epsilon to $10^{-8}$, under a cosine learning-rate schedule decayed to 10% of the peak, and BFloat16 mixed precision.
- Describes inference-only context extension of the models (Section 2.5): NTK-aware and dynamic NTK-aware interpolation of [[RoPE]], LogN-Scaling and layer-wise window attention, which together keep perplexity low beyond 8192 tokens on arXiv papers (Table 3).
- Describes the alignment of the chat models (Section 3): supervised fine-tuning on chat-style data, then reinforcement learning from human feedback in which a reward model trained on the same-sized Qwen drives [[Proximal policy optimization|PPO]] with a KL divergence coefficient of 0.04.

## Limits

- The report gives the series-level corpus ("up to 3 trillion tokens") and per-model training tokens in Table 1, but no per-model parameter count beyond the rounded sizes of its tables, and no description of the evaluation prompts beyond what Sections 3 to 5 report.