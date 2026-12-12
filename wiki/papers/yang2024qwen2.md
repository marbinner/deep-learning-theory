---
type: paper
title: "Qwen2 Technical Report"
authors: [An Yang, Baosong Yang, Binyuan Hui, Bo Zheng, Bowen Yu, Chang Zhou, Chengpeng Li, Chengyuan Li, Dayiheng Liu, Fei Huang, Guanting Dong, Haoran Wei, Huan Lin, Jialong Tang, Jialin Wang, Jian Yang, Jianhong Tu, Jianwei Zhang, Jianxin Ma, Jianxin Yang, Jin Xu, Jingren Zhou, Jinze Bai, Jinzheng He, Junyang Lin, Kai Dang, Keming Lu, Keqin Chen, Kexin Yang, Mei Li, Mingfeng Xue, Na Ni, Pei Zhang, Peng Wang, Ru Peng, Rui Men, Ruize Gao, Runji Lin, Shijie Wang, Shuai Bai, Sinan Tan, Tianhang Zhu, Tianhao Li, Tianyu Liu, Wenbin Ge, Xiaodong Deng, Xiaohuan Zhou, Xingzhang Ren, Xinyu Zhang, Xipin Wei, Xuancheng Ren, Xuejing Liu, Yang Fan, Yang Yao, Yichang Zhang, Yu Wan, Yunfei Chu, Yuqiong Liu, Zeyu Cui, Zhenru Zhang, Zhifang Guo, Zhihao Fan]
year: 2024
venue: "arXiv preprint"
arxiv: "2407.10671"
summary: Introduces the Qwen2 series of dense and mixture-of-experts language models from 0.5 to 72 billion parameters, their architecture, tokenizer, 7-trillion-token pretraining, long-context training, post-training and evaluation.
review: draft
---

## What it shows

- Qwen2 is a series of language models on the Transformer architecture, trained by next-token prediction and featuring self-attention with causal masks, comprising four dense models of 0.5, 1.5, 7 and 72 billion parameters and a mixture-of-experts model of 57 billion parameters, of which 14 billion are activated for each token (Sections 1, 2.2).
- The dense models use grouped-query attention, a SwiGLU activation, rotary position embeddings, query, key and value biases in attention, and RMSNorm with pre-normalization; Dual Chunk Attention with YaRN expands the context (Section 2.2.1).
- The MoE model replaces the feed-forward network of each layer by $n$ experts with a gated top-$k$ router (Equations (1) and (2)), uses fine-grained experts of smaller intermediate width with more of them activated per token, keeps shared experts alongside routed experts, the layer integrating both following Rajbhandari et al. 2022 and Dai et al. 2024 without saying that the shared experts act on every token, and initializes its experts by upcycling from a dense model with the parameters shuffled and 50% reinitialized (Section 2.2.2).
- Table 1 gives the 57B-A14B model a hidden size of 3,584, 28 layers, 28 query heads, 4 key and value heads, a head size of 128, an expert intermediate size of 2,560, 64 routed experts of which 8 are activated, 8 shared experts, untied embeddings, a vocabulary of 151,646 and 4.5 trillion trained tokens (Table 1).
- All models were pretrained on a dataset of over 7 trillion tokens; the MoE model received an additional 4.5 trillion tokens of pretraining, in line with upcycling; the context was extended from 4,096 to 32,768 tokens in the concluding phase, with the RoPE base raised from 10,000 to 1,000,000, and YaRN with Dual Chunk Attention extend inference to 131,072 tokens (Sections 3.1, 3.2).
- The instruction-tuned models are post-trained by supervised fine-tuning on over 500,000 examples, then offline direct preference optimization and online direct preference optimization with a reward model, with the Online Merging Optimizer to mitigate the alignment tax (Sections 4.2, 4.3).
- In evaluation, the base Qwen2-57B-A14B performs comparably to the 30-billion-parameter dense models Yi-1.5-34B and Qwen1.5-32B and outperforms them in coding and mathematics (Section 5.1.1, Table 3), and the instruction-tuned Qwen2-57B-A14B-Instruct is competitive with the 30B dense models and significantly outcompetes Mixtral-8x7B-Instruct (Section 5.2.1, Table 7).

## Limits

- The report does not state the pretraining optimizer, its learning rate or schedule, the pretraining batch size or the training precision for any model; the values in Section 4.2 are those of supervised fine-tuning.
- It calls the MoE model a 57B model with 14B activated parameters; the exact parameter count of the released weights is in the safetensors record of the model card on Hugging Face.
- The report does not state how many experts are dense or shared per layer beyond Table 1, does not describe any load-balancing loss for the MoE router, and does not say whether the model is trained to predict more than the next token.
- It gives no release date; the weights were published on Hugging Face in May and June 2024 (the repository creation date of the base model is 2024-05-22), and the arXiv submission is dated 2024-07-15.
