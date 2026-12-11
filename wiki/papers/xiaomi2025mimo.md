---
type: paper
title: "MiMo: Unlocking the Reasoning Potential of Language Model -- From Pretraining to Posttraining"
authors: ["LLM-Core Xiaomi", ":", "Bingquan Xia", "Bowen Shen", "Cici", "Dawei Zhu", "Di Zhang", "Gang Wang", "Hailin Zhang", "Huaqiu Liu", "Jiebao Xiao", "Jinhao Dong", "Liang Zhao", "Peidian Li", "Peng Wang", "Shihua Yu", "Shimao Chen", "Weikun Wang", "Wenhan Ma", "Xiangwei Deng", "Yi Huang", "Yifan Song", "Zihan Jiang", "Bowen Ye", "Can Cai", "Chenhong He", "Dong Zhang", "Duo Zhang", "Guoan Wang", "Hao Tian", "Haochen Zhao", "Heng Qu", "Hongshen Xu", "Jun Shi", "Kainan Bao", "Kai Fang", "Kang Zhou", "Kangyang Zhou", "Lei Li", "Menghang Zhu", "Nuo Chen", "Qiantong Wang", "Shaohui Liu", "Shicheng Li", "Shuhao Gu", "Shuhuai Ren", "Shuo Liu", "Sirui Deng", "Weiji Zhuang", "Weiwei Lv", "Wenyu Yang", "Xin Zhang", "Xing Yong", "Xing Zhang", "Xingchen Song", "Xinzhe Xu", "Xu Wang", "Yihan Yan", "Yu Tu", "Yuanyuan Tian", "Yudong Wang", "Yue Yu", "Zhenru Lin", "Zhichao Song", "Zihao Yue"]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.07608"
summary: "The technical report of MiMo-7B, a dense decoder-only language model trained from scratch for reasoning on 25 trillion tokens and post-trained by supervised fine-tuning and reinforcement learning."
review: draft
---

## What it shows

- The released weights and their licence are on the [[xiaomi2025model|model card]]; the card displays 8 billion parameters, and the safetensors index of the repository records 7,833,409,536.
- Section 2.1: MiMo-7B-Base is pretrained on approximately 25 trillion tokens of web pages, academic papers, books, programming code and synthetic reasoning data, in three stages: the second raises mathematics and code to about 70% of the mixture, and the third adds about 10% synthetic responses for mathematics, code and creative writing and extends the context length from 8,192 to 32,768 tokens.
- Section 2.2: the model is a decoder-only Transformer with Grouped-Query Attention, pre-RMSNorm, SwiGLU and rotary position embeddings, trained with an additional Multi-Token Prediction objective. Pre-training uses one MTP layer; after pre-training the layer is replicated into two copies and the copies are fine-tuned for speculative decoding, where the first MTP layer has an acceptance rate of about 90% on AIME24 and the third stays above 75%.
- Section 2.3: 36 Transformer layers, a hidden dimension of 4,096, a feed-forward intermediate dimension of 11,008, 32 attention heads and 8 key-value groups. Training uses AdamW with beta_1 = 0.9, beta_2 = 0.95 and weight decay 0.1, gradient clipping at norm 1.0, a rotary base of 10,000 in the first two stages and 640,000 in the third, a linear warmup to a learning rate of 1.07e-4 over 84 billion tokens, a constant phase, a cosine decay to 3e-5 over 7.5 trillion tokens, a second constant phase and a final cosine decay to 1e-5 over 500 billion tokens, and a batch size warmed up to 2,560 and then fixed at 640 in the third stage.
- Section 3.1: MiMo-7B-RL is trained from a supervised fine-tune of MiMo-7B-Base on about 500K samples, with a constant learning rate of 3e-5, a batch size of 128 and samples packed to 32,768 tokens.
- Sections 3.2 and 3.3: reinforcement learning uses 100K mathematics problems and 30K code problems with rule-based rewards and a modified Group Relative Policy Optimization: the KL loss is removed, dynamic sampling filters prompts with pass rates 0 and 1, the upper clip bound is raised, and a test-difficulty-driven code reward groups test cases by pass rate and scores them under a strict or a soft scheme, while easy problems are re-sampled with probability 10%.
- Sections 3.5 and 3.6: MiMo-7B-RL scores 68.2 on AIME 2024, 55.4 on AIME 2025, 95.8 on MATH500 and 57.8 on LiveCodeBench v5, which the report compares with OpenAI o1-mini and other reasoning models. Scaling the SFT data from about 500K to 6M instances and extending the RL generation budget from 32K to 48K produced MiMo-7B-RL-0530, whose scores reach 80.1 on AIME 2024 and 70.2 on AIME 2025.

## Limits

- The report gives no total parameter count, vocabulary size, training precision or unit for the batch size, and it reports no independent replication: the evaluations are run by the developer, and the results marked with an asterisk in Table 1 were obtained in its internal framework.
- The comparisons of MiMo-7B-Base with other base models share the same evaluation settings, and the results marked with an asterisk in Table 1 were obtained using the authors' internal evaluation framework.
- The report gives no ablation that separates the contributions of the data pipeline, the three-stage mixture and the MTP objective to the base model's reasoning potential.
