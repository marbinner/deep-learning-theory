---
type: paper
title: "Hunyuan-A13B Technical Report"
authors: ["Tencent Hunyuan Team", "Ao Liu", "Botong Zhou", "Can Xu", "Chayse Zhou", "ChenChen Zhang", "Chengcheng Xu", "Chenhao Wang", "Decheng Wu", "Dengpeng Wu", "Dian Jiao", "Dong Du", "Dong Wang", "Feng Zhang", "Fengzong Lian", "Guanghui Xu", "Guanwei Zhang", "Hai Wang", "Haipeng Luo", "Han Hu", "Huilin Xu", "Jiajia Wu", "Jianchen Zhu", "Jianfeng Yan", "Jiaqi Zhu", "Jihong Zhang", "Jinbao Xue", "Jun Xia", "Junqiang Zheng", "Kai Liu", "Kai Zhang", "Kai Zheng", "Kejiao Li", "Keyao Wang", "Lan Jiang", "Lixin Liu", "Lulu Wu", "Mengyuan Huang", "Peijie Yu", "Peiqi Wang", "Qian Wang", "Qianbiao Xiang", "Qibin Liu", "Qingfeng Sun", "Richard Guo", "Ruobing Xie", "Saiyong Yang", "Shaohua Chen", "Shihui Hu", "Shuai Li", "Shuaipeng Li", "Shuang Chen", "Suncong Zheng", "Tao Yang", "Tian Zhang", "Tinghao Yu", "Weidong Han", "Weijie Liu", "Weijin Zhou", "Weikang Wang", "Wesleye Chen", "Xiao Feng", "Xiaoqin Ren", "Xingwu Sun", "Xiong Kuang", "Xuemeng Huang", "Xun Cao", "Yanfeng Chen", "Yang Du", "Zhen Yang", "Yangyu Tao", "Yaping Deng", "Yi Shen", "Yigeng Hong", "Yiqi Chen"]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.27284"
summary: "The technical report of Hunyuan-A13B, Tencent's open-weight Mixture-of-Experts language model with 80 billion total and 13 billion active parameters, pretrained on 20T tokens and post-trained with a dual-mode chain-of-thought."
review: draft
---

## What it shows

- Hunyuan-A13B is a sparse Mixture-of-Experts language model with a fine-grained MoE architecture (Dai et al., 2024): 1 shared expert, always active, and 64 fine-grained non-shared experts with identical intermediate dimension, of which 8 are activated per token (Section 2.2).
- The model has 80 billion total parameters and activates 13 billion per input (Abstract, Section 2.2), with 32 layers, a hidden size of 4096, an FFN hidden size of 3072, 32 attention heads, 8 key/value heads, SwiGLU activation, grouped-query attention and a 128K vocabulary shared with Hunyuan-Large (Table 1).
- Pretraining has three stages: a foundation stage on 20T tokens with a warmup to $3\times 10^{-4}$ and a cosine decay to $3\times 10^{-5}$ over 13.5T tokens, a fast annealing stage of 300B tokens decaying to $8\times 10^{-6}$, and a long-context stage that expands the window from 32K to 256K tokens with NTK-aware positional encoding identical to Hunyuan-TurboS (Section 2.3).
- The pre-training corpus reuses the Hunyuan-TurboS curation pipeline with enhanced STEM data acquisition and cleaning, yielding 250 billion tokens of STEM pre-training data (Section 2.1).
- Post-training is a structured four-step framework: reasoning-oriented SFT, reasoning-oriented RL with Group Relative Policy Optimization (Shao et al., 2024) under outcome-reward and code-sandbox feedback with the KL constraint removed, all-scenarios SFT, and all-scenarios RL with generative reward models (Sections 3.1, 3.2).
- A dual-mode chain-of-thought is trained so that the model runs in a fast-thinking mode (an empty `<think>` block, the control tag `/no_think`) or a slow-thinking mode (step-by-step reasoning, the control tag `/think`), defaulting to slow thinking (Section 3.3).

## Limits

- The report is a technical report on one model: it gives no theorems, and its comparisons are of aggregate benchmark scores against a set of chosen baselines (Hunyuan-Large, Qwen2.5-72B-Instruct, Qwen3-A22B, DeepSeek-R1, openAI-o1).
- The report does not name the pre-training optimizer, its batch size, or the training precision.
- The report never says when the model was released, under what license, or what positional encoding the attention layers use; the long-context stage adopts an NTK-aware positional encoding, and "rope" appears in the report only in the title of the Peng–Quesnelle reference it cites.
- The released weights carry a context window of 32768 tokens in their configuration, while the report describes training to a 256K context.
