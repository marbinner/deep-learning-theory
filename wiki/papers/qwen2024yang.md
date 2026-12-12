---
type: paper
title: "Qwen2 Technical Report"
authors: ["An Yang", "Baosong Yang", "Binyuan Hui", "Bo Zheng", "Bowen Yu", "Chang Zhou", "Chengpeng Li", "Chengyuan Li", "Dayiheng Liu", "Fei Huang", "Guanting Dong", "Haoran Wei", "Huan Lin", "Jialong Tang", "Jialin Wang", "Jian Yang", "Jianhong Tu", "Jianwei Zhang", "Jianxin Ma", "Jianxin Yang", "Jin Xu", "Jingren Zhou", "Jinze Bai", "Jinzheng He", "Junyang Lin", "Kai Dang", "Keming Lu", "Keqin Chen", "Kexin Yang", "Mei Li", "Mingfeng Xue", "Na Ni", "Pei Zhang", "Peng Wang", "Ru Peng", "Rui Men", "Ruize Gao", "Runji Lin", "Shijie Wang", "Shuai Bai", "Sinan Tan", "Tianhang Zhu", "Tianhao Li", "Tianyu Liu", "Wenbin Ge", "Xiaodong Deng", "Xiaohuan Zhou", "Xingzhang Ren", "Xinyu Zhang", "Xipin Wei", "Xuancheng Ren", "Xuejing Liu", "Yang Fan", "Yang Yao", "Yichang Zhang", "Yu Wan", "Yunfei Chu", "Yuqiong Liu", "Zeyu Cui", "Zhenru Zhang", "Zhifang Guo", "Zhihao Fan"]
year: 2024
venue: "arXiv preprint"
arxiv: "2407.10671"
summary: "The Qwen2 Technical Report of July 2024: the Qwen2 series of dense models from 0.5 to 72 billion parameters and one mixture-of-experts model, their architecture, 7-trillion-token pretraining, long-context extension and post-training."
review: draft
---

## What it shows

- Qwen2 is a series of large language models grounded in the Transformer architecture and trained with next-token prediction, released as base models and as instruction-tuned models, with four dense models of 0.5, 1.5, 7 and 72 billion parameters and one mixture-of-experts model of 57 billion parameters of which 14 are active per token (Abstract; Section 1).
- The dense models are stacks of Transformer layers with causal attention mechanisms and feed-forward networks, with grouped-query attention instead of multi-head attention to optimize KV cache usage, SwiGLU activation, rotary positional embeddings, query-key-value bias in attention, and RMSNorm with pre-normalization (Sections 2.2 and 2.2.1).
- The tokenizer is the byte-level byte-pair encoding of Qwen, with a common vocabulary of 151,643 regular tokens and 3 control tokens; owing to considerations in distributed training, the effective size for the embeddings is larger (Section 2.1).
- Table 1 gives the architecture of every size: the 72B model has a hidden size of 8,192, 80 layers, 64 query heads, 8 KV heads, a head size of 128, an intermediate size of 29,568, untied embeddings, a vocabulary of 151,646 and 7 trillion trained tokens (Section 2.2.3).
- The pretraining data is a new large-scale high-quality multilingual dataset, expanded from 3 trillion tokens in Qwen1.5 to 7 trillion, with more code, mathematics and multilingual data in about 30 languages, refined heuristic and model-based filtering, Qwen models used to filter and to synthesize data, and the mixture of sources and domains optimized on scaled-down models; every dense model except the 0.5B, which trained on a 12-trillion-token dataset, was trained on it (Section 3.1).
- Similar to previous Qwen models, high-quality multi-task instruction data is integrated into the pretraining process to enhance in-context learning and instruction-following abilities (Section 3.1).
- The concluding phase of pre-training augmented the context length from 4,096 to 32,768 tokens and modified the base frequency of RoPE from 10,000 to 1,000,000; YARN and Dual Chunk Attention then let the models process sequences of up to 131,072 tokens (Section 3.2).
- The post-training combines supervised fine-tuning on more than 500,000 examples with direct preference optimization, offline and online, and introduces an Online Merging Optimizer to mitigate the alignment tax (Sections 4.2 and 4.3); the report says that all models underwent the supervised fine-tuning and the direct preference optimization (Section 1).
- The weights of the Qwen2 models are openly available on Hugging Face and ModelScope (Abstract).

## Limits

- It is a technical report, not a peer-reviewed paper: the architecture of the 72B model is tabulated but no derivation, ablation or proof accompanies it.
- It gives no pretraining optimizer, learning-rate schedule, batch size or numerical precision for the dense models; the learning rate, weight decay and clipping it reports (7e-6 to 7e-7, 0.1, 1.0) belong to the supervised fine-tuning of Section 4.2, which fine-tunes on an instruction dataset.
- The report does not name the licence of the weights; the licence question is taken from the release announcement and the repository, not from this report.
- It reports no exact parameter count for the 72B model beyond the rounded 72 billion of the introduction, and no count of the parameters that act on a token for the dense models.