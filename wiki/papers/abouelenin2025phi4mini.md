---
type: paper
title: "Phi-4-Mini Technical Report: Compact yet Powerful Multimodal Language Models via Mixture-of-LoRAs"
authors: [Microsoft, ":", Abdelrahman Abouelenin, Atabak Ashfaq, Adam Atkinson, Hany Awadalla, Nguyen Bach, Jianmin Bao, Alon Benhaim, Martin Cai, Vishrav Chaudhary, Congcong Chen, Dong Chen, Dongdong Chen, Junkun Chen, Weizhu Chen, Yen-Chun Chen, Yi-ling Chen, Qi Dai, Xiyang Dai, Ruchao Fan, Mei Gao, Min Gao, Amit Garg, Abhishek Goswami, Junheng Hao, Amr Hendy, Yuxuan Hu, Xin Jin, Mahmoud Khademi, Dongwoo Kim, Young Jin Kim, Gina Lee, Jinyu Li, Yunsheng Li, Chen Liang, Xihui Lin, Zeqi Lin, Mengchen Liu, Yang Liu, Gilsinia Lopez, Chong Luo, Piyush Madan, Vadim Mazalov, Arindam Mitra, Ali Mousavi, Anh Nguyen, Jing Pan, Daniel Perez-Becker, Jacob Platin, Thomas Portet, Kai Qiu, Bo Ren, Liliang Ren, Sambuddha Roy, Ning Shang, Yelong Shen, Saksham Singhal, Subhojit Som, Xia Song, Tetyana Sych, Praneetha Vaddamanu, Shuohang Wang, Yiming Wang, Zhenghao Wang, Haibin Wu, Haoran Xu, Weijian Xu, Yifan Yang, Ziyi Yang, Donghan Yu, Ishmam Zabir, Jianwen Zhang, Li Lyna Zhang, Yunan Zhang, Xiren Zhou]
year: 2025
venue: "arXiv preprint"
arxiv: "2503.01743"
summary: "The technical report of Phi-4-Mini, Microsoft's 3.8-billion-parameter language model with a 200K vocabulary and grouped-query attention, and of Phi-4-Multimodal, which adds vision and audio through Mixture-of-LoRAs."
review: draft
---

## What it shows

- Phi-4-Mini is a 3.8-billion-parameter language model trained on high-quality web and synthetic data, with an expanded vocabulary of 200K tokens over Phi-3.5-Mini and group query attention for more efficient long-sequence generation; Phi-4-Multimodal adds vision and speech/audio input modalities to the same language backbone through Mixture-of-LoRAs (Abstract).
- The language backbone has 32 Transformer layers with hidden state size 3,072 and tied input and output embeddings; each block holds [[Grouped-query attention]] with 24 query heads and 8 key and value heads, cutting the KV cache to one third of standard, and the RoPE configuration keeps 25% of the attention head dimension position-agnostic (Section 2.1).
- All Phi-4-Mini models use the o200k_base tiktoken tokenizer with a vocabulary size of 200,064, are decoder-only Transformers and support a 128K context length based on LongRoPE (Section 2).
- The pretraining corpus is 5 trillion tokens, built with better filtering, augmented math and coding data, Phi-4 synthetic data and a re-tuned mixture with more reasoning data (Section 3.1.1).
- Post-training data adds function calling, summarization, synthesized instruction-following and code completion data (Section 3.1.2); safety post-training follows the Phi-3 approach, with preference datasets and machine translation of the safety datasets to Tier 1 languages (Section 5.1).
- A separately trained, unreleased reasoning-enhanced Phi-4-Mini is pretrained on about 60B reasoning chain-of-thought tokens, fine-tuned on about 200K curated CoT samples and trained with Roll-Out DPO on 300K preference samples, reaching 50.0 on AIME 2024 and outperforming DeepSeek-R1-Distill-Llama-8B (Sections 2.2.2 and 4.2.3, Table 9).
- The peak learning rate follows the scaling rule of Bjorck et al. 2024, a power law in the total number of training tokens with exponent -0.32 and a constant $B$ tuned for this model, fitted by tuning across token counts from 12.5B to 50B (Section 2.1).

## Limits

- The report does not state the feed-forward width, the head dimension, the normalization layers, their placement, whether queries and keys are normalized, the attention biases or the tied-embedding share of the memory savings; the feed-forward width of 8,192, the head dimension of 128 (the width over the 24 query heads) and the absence of attention biases come from the configuration file of the released weights, whose numbers the report agrees with where it states them; the placement of the norms, the query-key normalization and the tied-embedding share are in neither the report nor the configuration, and the entry leaves the first two empty.
- The report does not name the optimizer, the learning-rate schedule beyond the peak-learning-rate rule, the batch size or the training precision, so those are left out of the entry.
- The report says the post-training data is larger and more diverse than Phi-3.5-Mini's but does not state the post-training recipe for the released checkpoint; the model card of the released weights ([[microsoft2025phi]]) names supervised fine-tuning and direct preference optimization.
- The reasoning-enhanced Phi-4-Mini is a separate experimental model that the report says will not be released concurrently, and its Roll-Out DPO data was not applied to the officially released checkpoint (Abstract footnote, Section 3.1.3); the entry's `post-training` and `reasoning-mode` describe the released Phi-4-mini-instruct.
- The report covers Phi-4-Multimodal in detail; this entry is of the language model, and the multimodal model is not a separate entry of the catalogue.
