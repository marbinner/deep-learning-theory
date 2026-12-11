---
type: paper
title: "Kimi Linear: An Expressive, Efficient Attention Architecture"
authors: ["Kimi Team", "Yu Zhang", "Zongyu Lin", "Xingcheng Yao", "Jiaxi Hu", "Fanqing Meng", "Chengyin Liu", "Xin Men", "Songlin Yang", "Zhiyuan Li", "Wentao Li", "Enzhe Lu", "Weizhou Liu", "Yanru Chen", "Weixin Xu", "Longhui Yu", "Yejie Wang", "Yu Fan", "Longguang Zhong", "Enming Yuan", "Dehao Zhang", "Yizhi Zhang", "T. Y. Liu", "Haiming Wang", "Shengjun Fang", "Weiran He", "Shaowei Liu", "Yiwei Li", "Jianlin Su", "Jiezhong Qiu", "Bo Pang", "Junjie Yan", "Zhejun Jiang", "Weixiao Huang", "Bohong Yin", "Jiacheng You", "Chu Wei", "Zhengtao Wang", "Chao Hong", "Yutian Chen", "Guanduo Chen", "Yucheng Wang", "Huabin Zheng", "Feng Wang", "Yibo Liu", "Mengnan Dong", "Zheng Zhang", "Siyuan Pan", "Wenhao Wu", "Yuhao Wu", "Longyu Guan", "Jiawen Tao", "Guohong Fu", "Xinran Xu", "Yuzhi Wang", "Guokun Lai", "Yuxin Wu", "Xinyu Zhou", "Zhilin Yang", "Yulun Du"]
year: 2025
venue: "arXiv preprint"
arxiv: "2510.26692"
url: https://huggingface.co/moonshotai/Kimi-Linear-48B-A3B-Instruct
summary: "The technical report of Kimi Linear, a 48B-parameter mixture-of-experts language model that interleaves Kimi Delta Attention with full attention in a 3:1 ratio."
review: draft
---

## What it shows

- Presents Kimi Linear, a hybrid linear attention architecture in which Kimi Delta Attention (KDA), a gated delta rule with a channel-wise (per-feature-dimension) forget gate, replaces most of the full attention layers: KDA extends Gated DeltaNet's head-wise scalar gate with a diagonalized gate, and is computed by a bespoke chunkwise algorithm built on a constrained variant of the Diagonal-Plus-Low-Rank transition matrices (Section 3, Eq. (1); Section 6.2).
- Describes the model architecture: the backbone follows Moonlight, three KDA layers are interleaved with one full Multi-Head Latent Attention (MLA) layer at a uniform 3:1 ratio chosen by ablation, the first layer is dense rather than a mixture of experts, each MoE layer activates 8 of 256 routed experts including one shared expert, giving 48B total and 3B active parameters per forward pass, and the full attention layers carry no positional encoding (NoPE), leaving position information to the KDA layers (Section 4; Section 5.4).
- Reports that with an identical training recipe (MuonClip optimizer, WSD schedule, 4,096-token context, 1.4T tokens), Kimi Linear outperforms full-attention MLA and a hybrid Gated DeltaNet (GDN-H) baseline across short-context, long-context and RL-style evaluations, reduces KV cache usage by up to 75%, and reaches up to $6\times$ decoding throughput at a 1M context (Abstract; Section 5.5; Section 5.6).
- Reports that the released checkpoint is pretrained on 5.7T tokens with the same procedure, supports a context length of up to 1 million tokens, and outperforms Moonlight across nearly all benchmarks in its 5.7T-token runs (Section 5.4.1; Appendix D).
- Describes the post-training recipe: multi-stage supervised fine-tuning extending the Kimi K2 SFT data with reasoning tasks, then RL on mathematics, code and STEM prompts with truncated importance sampling, a dynamically adjusted KL penalty and the PTX loss, using the RL algorithm of K1.5 (Section 5.4.2).
- Names the released checkpoints in its own links: the paper page of the report links the instruction-tuned checkpoint at `https://huggingface.co/moonshotai/Kimi-Linear-48B-A3B-Instruct`, whose page gives the licence of the weights as MIT, the task as text generation, and the parameter counts and context length (48B total, 3B activated, 1M) of the base and instruction-tuned checkpoints trained with 5.7T tokens.

## Limits

- The report is a technical report of a released model, not a theory paper: it states configurations, algorithms and empirical results, and its comparisons are between its own training runs at one scale.
- The claim that KDA enables a linear-attention architecture to outperform full attention under fair comparisons is an empirical observation at one model scale (48B total parameters), against one full-attention baseline and one hybrid baseline.
- The report gives the parameter counts as 48B and 3B and does not tabulate a layer-by-layer architecture; the numbers of the released configuration file (the layer counts of each token mixer, widths, head counts, vocabulary) are read from the published `config.json`, not from the report.
- The report does not tabulate the pretraining data beyond "the K2 pretraining corpus".
