---
type: paper
title: "Aya Vision: Advancing the Frontier of Multilingual Multimodality"
authors: [Saurabh Dash, Yiyang Nan, John Dang, Arash Ahmadian, Shivalika Singh, Madeline Smith, Bharat Venkitesh, Vlad Shmyhlo, Viraat Aryabumi, Walter Beller-Morales, Jeremy Pekmez, Jason Ozuzu, Pierre Richemond, Acyr Locatelli, Nick Frosst, Phil Blunsom, Aidan Gomez, Ivan Zhang, Marzieh Fadaee, Manoj Govindassamy, Sudip Roy, Matthias Gallé, Beyza Ermis, Ahmet Üstün, Sara Hooker]
year: 2025
venue: "arXiv preprint, arXiv:2505.08751"
arxiv: "2505.08751"
summary: "The technical report of Aya Vision, a family of open-weight multilingual vision-language models from Cohere in 8B and 32B sizes, with a late-fusion architecture and cross-modal model merging."
review: draft
---

## What it shows

- Aya Vision models follow the common late-fusion design of vision-language models: a vision encoder initialised from SigLIP-2, a connector that maps its features into the language model's embedding space, and a large language model initialised from a multilingually post-trained LLM ([[dash2025ayavision]], Section 4.1). The 32B model's language model is Aya-Expanse-32B, and the report's Table 6 gives the architecture of the two sizes: the 32B has a SigLIP-2 encoder of 27 layers and width 1152, a 428M-parameter SwiGLU connector and a 40-layer language model of width 8192 with 64 query heads and 8 key and value heads.
- Images are mapped to the nearest supported resolution, split into up to 12 non-overlapping tiles plus one resized thumbnail, encoded tile by tile, and a $2\times 2$ pixel shuffle and a 2-layer SwiGLU MLP reduce the image tokens by $4\times$ before the language model, with 1D tile tags `TILE_1, ..., TILE_N` and `TILE_GLOBAL` for the thumbnail (Section 4.1).
- The model is trained in two steps: vision-language alignment, which trains only the connector with the encoder and the language model frozen, and visual instruction fine-tuning, which trains the connector and the language model with the encoder frozen; both use AdamW and a cosine schedule, the 32B running 19k alignment steps at a peak learning rate of $10^{-3}$ and 31k fine-tuning steps at $5\times 10^{-4}$ with sequence packing to length 8192 (Section 4.2, Table 6).
- A cross-modal model merging, a linear interpolation between the weights of the text-only LLM and the backbone of the multimodal model, recovers the text-only capabilities lost in multimodal training; the report chooses an interpolation weight of $0.4$ for both sizes (Sections 3.2 and 7.1).
- Aya-Vision-8B achieves best-in-class multilingual multimodal performance against Qwen-2.5-VL-7B, Llama-3.2-11B-Vision, Pixtral 12B and Gemini-Flash-1.5-8B, and Aya-Vision-32B outperforms models more than twice its size, such as Molmo-72B and Llama-3.2-90B-Vision (Section 1; the Abstract names Qwen-2.5-VL-7B, Pixtral-12B and Llama-3.2-90B-Vision for the 8B).

## Limits

<!-- What the paper does not show, and any known criticism, with citations. -->

- The report gives the vision encoder of the 32B as `siglip2-so400m-patch16-512` (Section 4.1), while the model card of the released weights and the configuration of the released weights both describe a SigLIP-2 encoder of 364-pixel images and 14-pixel patches, whose tiles hold 169 visual tokens each; the report's number of image tokens for the 32B, 3,328, follows from 12 tiles of $32\times 32 = 1024$ patches plus the thumbnail at the 512 resolution, each tile reduced $4\times$ to 256 tokens.
- The report gives no count of pre-training tokens, no number of parameters for the connector's two linear layers separately, and no name for the normalization of the language model's blocks; it states the fine-tuning as supervised fine-tuning with the option of LoRA, and names no merged checkpoint of its own.