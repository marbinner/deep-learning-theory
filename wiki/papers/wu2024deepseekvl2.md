---
type: paper
title: "DeepSeek-VL2: Mixture-of-Experts Vision-Language Models for Advanced Multimodal Understanding"
authors: ["Zhiyu Wu", "Xiaokang Chen", "Zizheng Pan", "Xingchao Liu", "Wen Liu", "Damai Dai", "Huazuo Gao", "Yiyang Ma", "Chengyue Wu", "Bingxuan Wang", "Zhenda Xie", "Yu Wu", "Kai Hu", "Jiawei Wang", "Yaofeng Sun", "Yukun Li", "Yishi Piao", "Kang Guan", "Aixin Liu", "Xin Xie", "Yuxiang You", "Kai Dong", "Xingkai Yu", "Haowei Zhang", "Liang Zhao", "Yisong Wang", "Chong Ruan"]
year: 2024
venue: "arXiv preprint, arXiv:2412.10302"
arxiv: "2412.10302"
summary: "The technical report of DeepSeek-VL2, a series of mixture-of-experts vision-language models in three sizes, with a dynamic tiling SigLIP vision encoder and DeepSeekMoE language models with multi-head latent attention."
review: draft
---

## What it shows

- DeepSeek-VL2 is a series of large mixture-of-experts vision-language models in three variants, Tiny, Small and DeepSeek-VL2, with 1.0B, 2.8B and 4.5B activated parameters (Abstract; Conclusion).
- Its vision component is a dynamic tiling strategy that splits a high-resolution image into tiles of $384\times 384$ pixels, chosen from candidate resolutions to at most nine tiles plus one global thumbnail, and encodes each tile with a SigLIP-SO400M-384 encoder; a $2\times 2$ pixel shuffle and a two-layer MLP project the tile embeddings into the language model's embedding space (Section 2).
- Its language component is a DeepSeekMoE language model with multi-head latent attention, which compresses the key-value cache into a latent vector of rank 512; the largest variant has 30 layers of width 2560, 32 attention heads, 72 routed experts and 2 shared experts, 6 experts per token, sigmoid router scores and a per-expert correction bias (Table 1). The width of an expert, 1536, is the released configuration's `moe_intermediate_size`, which Table 1 does not list.
- The model is trained in three stages, vision-language alignment with the language model frozen, vision-language pretraining and supervised fine-tuning, with AdamW, a cosine schedule in the first stage, a step-decay schedule in the second and a constant rate in the third (Section 4.1, Table 2).
- DeepSeek-VL2 reaches competitive or state-of-the-art performance with similar or fewer activated parameters compared to existing open-source dense and MoE-based models, on visual question answering, optical character recognition, document, table and chart understanding, and visual grounding (Abstract, Sections 4, 5).

## Limits

- The report gives the activated parameters of the three language models as 0.57B, 2.4B and 4.1B in Table 2 but 1.0B, 2.8B and 4.5B in the abstract and the conclusion, without saying what the difference counts.
- It states no name for the feed-forward activation of the language model, no per-head key or value counts for its attention, and no reinforcement-learning stage; the context window holds only a few images per chat session, and the authors leave the extension of it, the robustness on blurry images and unseen objects, and the reasoning capability as future work.