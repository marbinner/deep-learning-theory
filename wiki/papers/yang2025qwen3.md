---
type: paper
title: "Qwen3 Technical Report"
authors: ["An Yang", "Anfeng Li", "Baosong Yang", "Beichen Zhang", "Binyuan Hui", "Bo Zheng", "Bowen Yu", "Chang Gao", "Chengen Huang", "Chenxu Lv", "Chujie Zheng", "Dayiheng Liu", "Fan Zhou", "Fei Huang", "Feng Hu", "Hao Ge", "Haoran Wei", "Huan Lin", "Jialong Tang", "Jian Yang", "Jianhong Tu", "Jianwei Zhang", "Jianxin Yang", "Jiaxi Yang", "Jing Zhou", "Jingren Zhou", "Junyang Lin", "Kai Dang", "Keqin Bao", "Kexin Yang", "Le Yu", "Lianghao Deng", "Mei Li", "Mingfeng Xue", "Mingze Li", "Pei Zhang", "Peng Wang", "Qin Zhu", "Rui Men", "Ruize Gao", "Shixuan Liu", "Shuang Luo", "Tianhao Li", "Tianyi Tang", "Wenbiao Yin", "Xingzhang Ren", "Xinyu Wang", "Xinyu Zhang", "Xuancheng Ren", "Yang Fan", "Yang Su", "Yichang Zhang", "Yinger Zhang", "Yu Wan", "Yuqiong Liu", "Zekun Wang", "Zeyu Cui", "Zhenru Zhang", "Zhipeng Zhou", "Zihan Qiu"]
year: 2025
venue: "arXiv preprint, arXiv:2505.09388"
arxiv: "2505.09388"
doi: 10.48550/arXiv.2505.09388
summary: "The technical report of Qwen3, a family of open-weight dense and mixture-of-experts language models from 0.6B to 235B parameters, with thinking and non-thinking modes in one model and distillation from larger models for small models."
review: draft
---

## What it shows

- Presents Qwen3, a collection of open-weight dense and Mixture-of-Experts (MoE) language models with parameter scales from 0.6B to 235B, pretrained on 36T tokens covering 119 languages and dialects (Abstract, Section 1).
- Describes the architecture: the dense models use grouped-query attention, SwiGLU, RoPE and RMSNorm with pre-normalization, no QKV-bias and QK-Norm (Section 2); the MoE models share this architecture, follow Qwen2.5-MoE and fine-grained expert segmentation, have 128 experts with 8 activated per token, exclude shared experts, and adopt the global-batch load balancing loss (Section 2, Table 2).
- Reports Qwen3-30B-A3B as an MoE model with 48 layers, 32 query heads and 4 key/value heads, 128 total experts of which 8 activated, and a context length of 128K (Table 2).
- Describes the three-stage pre-training: a general stage on over 30T tokens at sequence length 4,096, a reasoning stage on about 5T higher-quality tokens, and a long-context stage on hundreds of billions of tokens at sequence length 32,768, with the RoPE base frequency raised from 10,000 to 1,000,000 and YaRN and Dual Chunk Attention for four-fold length extension at inference (Section 3.2).
- Describes the four-stage post-training of the flagship models (long-CoT cold start, reasoning RL with GRPO, thinking mode fusion, general RL), and, for the lightweight models including Qwen3-30B-A3B, the strong-to-weak distillation in two phases (off-policy and on-policy) (Section 4, Section 4.5).
- Evaluates the base models on 15 benchmarks (Section 3.3) and the post-trained models in thinking and non-thinking mode on 23 benchmarks (Section 4.6), reporting that Qwen3-30B-A3B is competitive with models of close or larger parameter count.

## Limits

- The report is a technical report of a released model, not a theory paper: it states configurations and empirical results and proves no theorem.
- Pre-training hyper-parameters (learning rate, batch size) are said to be set by scaling-law predictions for each model and are not given as numbers (Section 3.2).
- The distillation of Qwen3-30B-A3B is described for lightweight models generally; the report names the teacher models as Qwen3-32B or Qwen3-235B-A22B without saying which one taught Qwen3-30B-A3B (Section 4.5).
