---
type: paper
title: "Qwen2.5 Technical Report"
authors: [Qwen, ":", An Yang, Baosong Yang, Beichen Zhang, Binyuan Hui, Bo Zheng, Bowen Yu, Chengyuan Li, Dayiheng Liu, Fei Huang, Haoran Wei, Huan Lin, Jian Yang, Jianhong Tu, Jianwei Zhang, Jianxin Yang, Jiaxi Yang, Jingren Zhou, Junyang Lin, Kai Dang, Keming Lu, Keqin Bao, Kexin Yang, Le Yu, Mei Li, Mingfeng Xue, Pei Zhang, Qin Zhu, Rui Men, Runji Lin, Tianhao Li, Tianyi Tang, Tingyu Xia, Xingzhang Ren, Xuancheng Ren, Yang Fan, Yang Su, Yichang Zhang, Yu Wan, Yuqiong Liu, Zeyu Cui, Zhenru Zhang, Zihan Qiu]
year: 2024
venue: "arXiv preprint"
arxiv: "2412.15115"
summary: Introduces the Qwen2.5 series of dense and mixture-of-experts language models, their architecture, tokenizer, 18-trillion-token pretraining, long-context extension, post-training and evaluation.
review: draft
---

## What it shows

- Qwen2.5 is a series of dense decoder-only language models at 0.5B, 1.5B, 3B, 7B, 14B, 32B and 72B parameters, released as base and instruction-tuned models with open weights, together with two proprietary mixture-of-experts API models, Qwen2.5-Turbo and Qwen2.5-Plus (Abstract and Section 1).
- The dense models keep the decoder architecture of Qwen2: grouped-query attention, a SwiGLU feed-forward block, rotary position embeddings, query, key and value biases in attention, and RMSNorm with pre-normalization (Section 2).
- The tokenizer is byte-level byte-pair encoding with 151,643 regular tokens and 22 control tokens (Section 2).
- Table 1 gives the 72B model 80 layers, 64 query heads and 8 key and value heads, untied embeddings, a 128K context and an 8K generation length, under the Qwen licence (Table 1).
- Pretraining uses 18 trillion tokens, with data filtered and rebalanced across domains and augmented with synthetic data and data from Qwen2.5-Math and Qwen2.5-Coder (Abstract; Section 3.1).
- Scaling laws set the batch size and learning rate; long-context pretraining extends the context from 4,096 to 32,768 tokens for every model variant except Qwen2.5-Turbo, with the rotary base raised from 10,000 to 1,000,000 by ABF, and YaRN with Dual Chunk Attention extends inference to 131,072 tokens for the other models, while Qwen2.5-Turbo reaches 1 million tokens (Sections 3.2 and 3.3).
- Post-training of the instruction-tuned models uses over one million supervised fine-tuning examples, offline direct preference optimization and online group relative policy optimization (Abstract; Sections 4.1 to 4.3).

## Limits

- The report does not give the pretraining optimizer, learning-rate schedule, batch size or numerical precision for the 72B model; it describes the scaling-law method that sets the batch size and learning rate but not the values chosen (Section 3.2).
- It calls the model a 72B model and Table 1 gives only that label; the exact parameter count is in the model card of the released weights.
- It gives no release date; the citation block of the model card gives September 2024.
- The evaluation reports benchmark scores and human-preference results; the report contains no theorem about the models.
