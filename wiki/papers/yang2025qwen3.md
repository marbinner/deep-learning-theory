---
type: paper
title: "Qwen3 Technical Report"
authors: [An Yang, Anfeng Li, Baosong Yang, Beichen Zhang, Binyuan Hui, Bo Zheng, Bowen Yu, Chang Gao, Chengen Huang, Chenxu Lv, Chujie Zheng, Dayiheng Liu, Fan Zhou, Fei Huang, Feng Hu, Hao Ge, Haoran Wei, Huan Lin, Jialong Tang, Jian Yang, Jianhong Tu, Jianwei Zhang, Jianxin Yang, Jiaxi Yang, Jing Zhou, Jingren Zhou, Junyang Lin, Kai Dang, Keqin Bao, Kexin Yang, Le Yu, Lianghao Deng, Mei Li, Mingfeng Xue, Mingze Li, Pei Zhang, Peng Wang, Qin Zhu, Rui Men, Ruize Gao, Shixuan Liu, Shuang Luo, Tianhao Li, Tianyi Tang, Wenbiao Yin, Xingzhang Ren, Xinyu Wang, Xinyu Zhang, Xuancheng Ren, Yang Fan, Yang Su, Yichang Zhang, Yinger Zhang, Yu Wan, Yuqiong Liu, Zekun Wang, Zeyu Cui, Zhenru Zhang, Zhipeng Zhou, Zihan Qiu]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.09388"
summary: Introduces the Qwen3 series of open-weight dense and mixture-of-experts language models, from 0.6 to 235 billion parameters, with thinking and non-thinking modes in one model and a strong-to-weak distillation pipeline.
review: draft
---

## What it shows

- The Qwen3 series has six dense models, Qwen3-0.6B, 1.7B, 4B, 8B, 14B and 32B, and two mixture-of-experts models, Qwen3-30B-A3B and Qwen3-235B-A22B, all released under Apache 2.0 (Abstract and Section 2).
- The dense models use grouped-query attention, SwiGLU, rotary position embeddings and RMSNorm with pre-normalization; they remove the QKV bias of Qwen2 and add QK-norm to the attention mechanism (Section 2).
- Qwen3-32B has 64 layers, 64 query heads and 8 key and value heads, untied input and output embeddings, and a context length of 128K (Table 1).
- All models are pretrained on 36 trillion tokens in 119 languages and dialects, in three stages: a general stage of over 30 trillion tokens at a sequence length of 4,096, a reasoning stage of about 5 trillion tokens at 4,096, and a long-context stage of hundreds of billions of tokens at 32,768, which raises the rotary base from 10,000 to 1,000,000 and adds YaRN and dual chunk attention for a four-fold extension at inference (Sections 3.1 and 3.2).
- Post-training of the flagship models has four stages: long chain-of-thought cold-start supervised fine-tuning, reasoning reinforcement learning with GRPO on 3,995 query-verifier pairs, thinking mode fusion by continual supervised fine-tuning with a chat template that carries `/think` and `/no_think` flags, and general reinforcement learning over more than 20 tasks (Sections 4.1 to 4.4).
- The thinking and non-thinking modes are fused into one model, and a thinking budget stops the reasoning at a threshold chosen by the user (Section 4.3).
- Smaller models are post-trained by strong-to-weak distillation from Qwen3-32B or Qwen3-235B-A22B, in an off-policy phase and an on-policy phase that aligns the student's logits with the teacher's by a KL divergence (Section 4.5).
- The report evaluates the base and post-trained models on general, mathematical, coding, agentic and multilingual benchmarks; Qwen3-32B (Thinking) outperforms [[QwQ-32B]] on 17 of 23 benchmarks, and Qwen3-32B (Non-thinking) performs on par with Qwen2.5-72B-Instruct on the general tasks (Sections 3.3 and 4.6, Tables 4, 13 and 14).

## Limits

- The report describes trained models: it states no theorem and gives no guarantee, and the comparisons with other models are the report's own evaluation, not an independent benchmark.
- It gives no optimizer, learning-rate values, batch size or number format for pretraining; it says that scaling laws were used to predict the optimal learning rate and batch size for each model, and that the learning-rate decay is accelerated in the reasoning stage (Section 3.2).
- The architecture section names the components but does not give the hidden size, the feed-forward width or the head dimension; those are read from the published configuration file of the released weights. It gives the parameter count as 32B, rounded (Table 4).
- The report gives the vocabulary as 151,669 tokens (Section 2), while the configuration file of the released weights gives 151,936.
- Table 1 gives the context length of Qwen3-32B as 128K, while Section 3.2 gives 32,768 for the end of pretraining and the model card describes 32,768 as native and 131,072 as reached with YaRN.
