---
type: paper
title: "StarCoder 2 and The Stack v2: The Next Generation"
authors: [Anton Lozhkov, Raymond Li, Loubna Ben Allal, Federico Cassano, Joel Lamy-Poirier, Nouamane Tazi, Ao Tang, Dmytro Pykhtar, Jiawei Liu, Yuxiang Wei, Tianyang Liu, Max Tian, Denis Kocetkov, Arthur Zucker, Younes Belkada, Zijian Wang, Qian Liu, Dmitry Abulkhanov, Indraneil Paul, Zhuang Li, Wen-Ding Li, Megan Risdal, Jia Li, Jian Zhu, Terry Yue Zhuo, Evgenii Zheltonozhskii, Nii Osae Osae Dade, Wenhao Yu, Lucas Krauß, Naman Jain, Yixuan Su, Xuanli He, Manan Dey, Edoardo Abati, Yekun Chai, Niklas Muennighoff, Xiangru Tang, Muhtasham Oblokulov, Christopher Akiki, Marc Marone, Chenghao Mou, Mayank Mishra, Alex Gu, Binyuan Hui, Tri Dao, Armel Zebaze, Olivier Dehaene, Nicolas Patry, Canwen Xu, Julian McAuley, Han Hu, Torsten Scholak, Sebastien Paquet, Jennifer Robinson, Carolyn Jane Anderson, Nicolas Chapados, Mostofa Patwary, Nima Tajbakhsh, Yacine Jernite, Carlos Muñoz Ferrandis, Lingming Zhang, Sean Hughes, Thomas Wolf, Arjun Guha, Leandro von Werra, Harm de Vries]
year: 2024
arxiv: "2402.19173"
summary: "Reports StarCoder2, the BigCode community's 3B, 7B and 15B code models with grouped-query attention, rotary position encodings and a 16k long-context stage, pretrained on 3.1 to 4.1 trillion tokens of The Stack v2 and its companion sources."
aliases: [starcoder2report]
review: draft
---

## What it shows

- StarCoder2 comes in three sizes, 3B, 7B and 15B, trained on 3.1T, 3.5T and 4.1T tokens of The Stack v2 and its companion sources (Table 7, Section 6.3); the Stack v2 training set has 900B+ unique tokens, 4x the first StarCoder dataset (Section 1).
- The architecture of StarCoder2 changes two things against StarCoderBase: learned positional embeddings are replaced with rotary position encodings, and multi-query attention with grouped-query attention that keeps the number of key-value heads low — 2 for the 3B and 4 for the 7B and 15B (Section 6.1); Table 6 gives the rest: hidden size 3072/4608/6144, 24/36/48 heads, 2/4/4 key-value heads, 30/32/40 layers, vocabulary 49,152, sequence length base-4k/long-16k, positional encodings RoPE.
- Base training ran with a sequence length of 4,096 using Adam with weight decay 0.1, without dropout, a cosine decay of the learning rate after a linear warmup of 1,000 iterations, at a batch size of 2.6M/3.5M/4.1M; StarCoder2-15B was scheduled for 1.1M iterations but early-stopped after 1M, and its RoPE base was parsed as 1e4 rather than 1e5 by a bug in the training configuration (Section 6.3, Tables 7 and 8).
- Each model was further pre-trained for long context on 200B tokens from the same corpus at a context length of 16,384 with a sliding window of 4,096 and FlashAttention-2, with an increased RoPE base and the same optimizer configuration (Section 6.3, Table 8).
- The tokenizer is the byte-level byte-pair encoding of StarCoderBase, with a vocabulary of 49,152 tokens including sentinel tokens and the digit-splitter and regex splitter of the GPT-2 pre-tokenizer (Section 6.2).
- On evaluations, StarCoder2-15B significantly outperforms other models of comparable size and matches or outperforms CodeLlama-34B; it matches or outperforms DeepSeekCoder-33B on low-resource programming languages and outperforms it on benchmarks that require reasoning about code execution or mathematics, while DeepSeekCoder-33B is best at code completion for high-resource languages (Section 1, Section 7).

## Limits

- The paper states no exact parameter count: the sizes are the approximations 3B, 7B and 15B (Abstract, Section 1).
- The paper does not state the activation function, the normalization layer, the residual connections, the head dimension, whether the input and output embeddings are tied, or the QK normalization of the models; Table 6 gives the hidden dimension, heads, key-value heads, layers, vocabulary, sequence length and positional encodings only.
- The training precision is not stated in the report; the model card on Hugging Face says bfloat16.
- The RoPE base of the StarCoder2-15B base models is 1e4, which the report says is a bug in parsing the training configuration, against the base period of 1e5 that Section 6.1 says the models use; the released configuration of the 15B weights has rope_theta 100000.
- The CO2 estimate for the 15B model was not in the version of the paper of 2024-02-29 ("The paper will soon be updated with estimates for the 15B model", Section 6.4).
