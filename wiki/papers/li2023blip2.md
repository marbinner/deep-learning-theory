---
type: paper
title: "BLIP-2: Bootstrapping Language-Image Pre-training with Frozen Image Encoders and Large Language Models"
authors: [Junnan Li, Dongxu Li, Silvio Savarese, Steven Hoi]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning (ICML 2023), PMLR 202:19730-19742"
arxiv: "2301.12597"
summary: "Introduces BLIP-2, a vision-language pre-training method that bridges a frozen image encoder and a frozen large language model with a lightweight Querying Transformer trained in two stages."
review: draft
---

## What it shows

- BLIP-2 bootstraps vision-language pre-training from off-the-shelf frozen pre-trained image encoders and frozen large language models, bridging the modality gap with a lightweight Querying Transformer (Q-Former) that is pre-trained in two stages: vision-language representation learning from a frozen image encoder, then vision-to-language generative learning from a frozen language model (Abstract; Section 3).
- The Q-Former consists of two transformer submodules that share the same self-attention layers, an image transformer that interacts with the frozen image encoder and a text transformer, initialized from BERT-base with randomly initialized cross-attention layers, and contains 188M parameters; it uses 32 queries of dimension 768 (Section 3.1).
- In the second stage a fully-connected layer linearly projects the output query embeddings into the LLM's text-embedding dimension and prepends them as soft visual prompts; the authors experiment with decoder-based LLMs (OPT) trained with the language modeling loss and encoder-decoder-based LLMs (FlanT5) trained with the prefix language modeling loss (Section 3.3).
- BLIP-2 outperforms Flamingo80B by 8.7% on zero-shot VQAv2 while using 54 times fewer trainable parameters (Abstract; Section 4.1, Table 2); its variants pair ViT-L or ViT-g image encoders with OPT (2.7B, 6.7B) or FlanT5 (XL, XXL) language models, with 103M–108M trainable and 3.1B–12.1B total parameters (Table 2).
- Pre-training uses 129M images from COCO, Visual Genome, CC3M, CC12M, SBU and 115M from LAION400M with CapFilt synthetic captions, 250k steps in the first stage and 80k in the second, AdamW with a cosine learning-rate decay of peak 1e-4 and a 2k-step linear warmup, and the frozen ViTs and LLMs kept in FP16 (BFloat16 for FlanT5) (Section 3.4).

## Limits

- The pre-training data is 129M images, each a single image-text pair; the authors report that BLIP-2 shows no in-context learning from a few image-text examples, which they attribute to this single-pair dataset (Section 5).
- Because the image encoder and the language model are frozen, BLIP-2 inherits their risks, such as offensive language, social bias and leaked private information (Section 5).
- The paper states the architecture of the Q-Former and the pre-training settings but does not give the per-component layer counts, widths or head counts of the frozen ViT and LLM, nor a total parameter count for any variant beyond the rounded figures of Table 2.