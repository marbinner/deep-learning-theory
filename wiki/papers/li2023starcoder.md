---
type: paper
title: "StarCoder: may the source be with you!"
authors: [Raymond Li, Loubna Ben Allal, Yangtian Zi, Niklas Muennighoff, Denis Kocetkov, Chenghao Mou, Marc Marone, Christopher Akiki, Jia Li, Jenny Chim, Qian Liu, Evgenii Zheltonozhskii, Terry Yue Zhuo, Thomas Wang, Olivier Dehaene, Mishig Davaadorj, Joel Lamy-Poirier, João Monteiro, Oleh Shliazhko, Nicolas Gontier, Nicholas Meade, Armel Zebaze, Ming-Ho Yee, Logesh Kumar Umapathi, Jian Zhu, Benjamin Lipkin, Muhtasham Oblokulov, Zhiruo Wang, Rudra Murthy, Jason Stillerman, Siva Sankalp Patel, Dmitry Abulkhanov, Marco Zocca, Manan Dey, Zhihan Zhang, Nour Fahmy, Urvashi Bhattacharyya, Wenhao Yu, Swayam Singh, Sasha Luccioni, Paulo Villegas, Maxim Kunakov, Fedor Zhdanov, Manuel Romero, Tony Lee, Nadav Timor, Jennifer Ding, Claire Schlesinger, Hailey Schoelkopf, Jan Ebert, Tri Dao, Mayank Mishra, Alex Gu, Jennifer Robinson, Carolyn Jane Anderson, Brendan Dolan-Gavitt, Danish Contractor, Siva Reddy, Daniel Fried, Dzmitry Bahdanau, Yacine Jernite, Carlos Muñoz Ferrandis, Sean Hughes, Thomas Wolf, Arjun Guha, Leandro von Werra, Harm de Vries]
year: 2023
venue: "Transactions on Machine Learning Research (TMLR), 2023"
arxiv: "2305.06161"
summary: Reports StarCoder and StarCoderBase, the BigCode community's 15.5-billion-parameter open-access code models with multi-query attention and an 8K context, trained on one trillion tokens from The Stack and fine-tuned on 35B Python tokens.
aliases: [starcoderreport]
review: draft
---

## What it shows

- StarCoder and StarCoderBase are 15.5B-parameter open-access code models developed and released by the BigCode community, both trained on permissively licensed data from The Stack (Section 1).
- StarCoderBase was pretrained on one trillion tokens sourced from 80+ programming languages, GitHub issues, Git commits and Jupyter notebooks, for 250k iterations at a batch size of 4M tokens with Adam and a cosine learning-rate schedule; StarCoder is StarCoderBase fine-tuned on 35B Python tokens for roughly 2 epochs (Section 1, Section 5).
- Both models use a decoder-only Transformer with Multi-Query-Attention and learned absolute positional embeddings, an 8K context length, and Fill-in-the-Middle transformations of the training data; the architecture hyperparameters are a hidden size of 6144, an intermediate size of 24576, 8192 position embeddings, 48 attention heads, 40 hidden layers and about 15.5B parameters (Table 11).
- The tokenizer is a byte-level byte-pair encoding with a vocabulary of 49,152 tokens, including sentinel tokens, with the digit-splitter and regex splitter of the GPT-2 pre-tokenizer (Section 5.3).
- Training ran on 512 A100 80 GB GPUs over 64 nodes with a 3D-parallel layout and a global batch size of 512, equivalent to 4M tokens, in BF16 with FP32 gradient reduction (Section 5.6).
- StarCoderBase outperforms every open Code LLM that supports multiple programming languages and matches or outperforms the OpenAI code-cushman-001 model, while StarCoder outperforms every model fine-tuned on Python and retains its performance on other programming languages (Abstract, Section 6). On the multilingual Multi-Ocra evaluation, code-cushman-001 outperforms StarCoderBase by more than 5% on C++, Java, Ruby and Swift, so the "matches or outperforms" claim is not uniform across languages (Section 6.3).

## Limits

- The paper does not state the activation function, the normalization, the residual connections, the head dimension, whether the input and output embeddings are tied, or the QK normalization of the model; the architecture table gives the hidden and intermediate sizes, the number of heads and layers, the attention type and the parameter count only (Table 11).
- The paper reports the parameter count as an approximation, "≈ 15.5B", and gives no exact count (Table 11).
- The paper does not describe the post-training of StarCoder beyond Python fine-tuning: no instruction tuning, reinforcement learning from human feedback, or preference training is reported (Section 5).
- The paper does not give the learning-rate hyperparameters of the tokenizer training. The PII detection model (StarEncoder, an encoder fine-tuned for named-entity recognition) is described in Section 4; the attribution tracing is not a model but a Bloom-filter membership check over a BM25 Elasticsearch index (Section 9).
- Evaluations of safety, bias and memorization are reported as findings of the community rather than as theorems, and the paper itself notes that deployments need to further red-team the model and add safety layers (Section 7.3).