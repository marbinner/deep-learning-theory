---
type: paper
title: "Qwen2 Technical Report"
authors: [An Yang, Baosong Yang, Binyuan Hui, Bo Zheng, Bowen Yu, Chang Zhou, Chengpeng Li, Chengyuan Li, Dayiheng Liu, Fei Huang, Guanting Dong, Haoran Wei, Huan Lin, Jialong Tang, Jialin Wang, Jian Yang, Jianhong Tu, Jianwei Zhang, Jianxin Ma, Jianxin Yang, Jin Xu, Jingren Zhou, Jinze Bai, Jinzheng He, Junyang Lin, Kai Dang, Keming Lu, Keqin Chen, Kexin Yang, Mei Li, Mingfeng Xue, Na Ni, Pei Zhang, Peng Wang, Ru Peng, Rui Men, Ruize Gao, Runji Lin, Shijie Wang, Shuai Bai, Sinan Tan, Tianhang Zhu, Tianhao Li, Tianyu Liu, Wenbin Ge, Xiaodong Deng, Xiaohuan Zhou, Xingzhang Ren, Xinyu Zhang, Xipin Wei, Xuancheng Ren, Xuejing Liu, Yang Fan, Yang Yao, Yichang Zhang, Yu Wan, Yunfei Chu, Yuqiong Liu, Zeyu Cui, Zhenru Zhang, Zhifang Guo, Zhihao Fan]
year: 2024
venue: "arXiv preprint"
arxiv: "2407.10671"
summary: Introduces the Qwen2 series of dense and mixture-of-experts language models, their architecture, tokenizer, seven-trillion-token pretraining, long-context training, post-training and evaluation.
review: draft
---

## What it shows

- Qwen2 is a series of dense language models at 0.5B, 1.5B, 7B and 72B parameters and a mixture-of-experts model of 57B parameters with 14B activated, released as base and instruction-tuned models with open weights (Abstract; Section 1).
- The dense models use grouped-query attention, a SwiGLU feed-forward block, rotary position embeddings, query, key and value biases in attention, and RMSNorm with pre-normalization (Section 2.2.1).
- The tokenizer is byte-level byte-pair encoding with 151,643 regular tokens and 3 control tokens (Section 2.1).
- Table 1 gives the 72B model 80 layers, a hidden size of 8,192, 64 query heads and 8 key and value heads, a feed-forward width of 29,568, untied embeddings and a vocabulary of 151,646 tokens, and gives 7 trillion trained tokens for it (Table 1).
- The pre-training data was expanded from 3 trillion tokens in Qwen1.5 to 7 trillion tokens in Qwen2 (Section 3.1).
- Post-training of the instruction-tuned models uses supervised fine-tuning and reinforcement learning from human feedback (Section 4).

## Limits

- The report gives no optimizer, learning-rate schedule, batch size or numerical precision for pretraining.
- It describes the Qwen2 models and states the size of the Qwen1.5 pretraining corpus only in passing; it gives no architecture numbers for Qwen1.5 models.
- It reports benchmark scores and human-preference results; it contains no theorem about the models.
