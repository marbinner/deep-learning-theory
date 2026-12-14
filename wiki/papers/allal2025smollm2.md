---
type: paper
title: "SmolLM2: When Smol Goes Big -- Data-Centric Training of a Small Language Model"
authors: [Loubna Ben Allal, Anton Lozhkov, Elie Bakouch, Gabriel Martín Blázquez, Guilherme Penedo, Lewis Tunstall, Andrés Marafioti, Hynek Kydlíček, Agustín Piqueres Lajarín, Vaibhav Srivastav, Joshua Lochner, Caleb Fahlgren, Xuan-Son Nguyen, Clémentine Fourrier, Ben Burtenshaw, Hugo Larcher, Haojun Zhao, Cyril Zakka, Mathieu Morlon, Colin Raffel, Leandro von Werra, Thomas Wolf]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.02737"
summary: Reports the SmolLM2 family of small language models of Hugging Face, the 1.7B base model pretrained on 11T tokens in four stages of web, code and mathematics data, post-trained into an instruct model.
aliases: [smollm2report]
review: draft
---

## What it shows

- SmolLM2 is a family of compact language models of 135M, 360M and 1.7B parameters; the 1.7B model is a 1.7-billion-parameter transformer based on the Llama architecture, overtrained on about 11 trillion tokens in a multi-stage process that mixes web text with specialized mathematics, code and instruction-following data (Abstract, Section 3.1, Section 4).
- The base model has 24 layers, a model dimension of 2,048, an FFN dimension of 8,192, 32 attention heads, tied embeddings, RoPE positional embeddings with theta 10,000 and the SwiGLU activation (Appendix A, Table 6); the sequence length is 2,048 before the context is extended to 8k tokens (Section 4.6).
- Pretraining runs on 256 H100 GPUs with the nanotron framework, with the AdamW optimizer (`beta`, `beta_2`) = (0.9, 0.95), a warmup-stable-decay schedule with a 2,000-step warmup, a peak learning rate of 5e-4 and a linear decay to zero over the last 10% of the steps, a batch of 2M tokens, and a tokenizer of vocabulary size 49,152 (Section 4.1, Appendix A).
- The four pretraining stages mix FineWeb-Edu, DCLM, StarCoderData, OpenWebMath, InfiMM-WebMath, Stack-Edu, FineMath and Cosmopedia-v2 in changing proportions; the final decay stage takes mathematics to 14% and code to 24% of the mixture (Sections 4.2-4.5, Figure 2).
- After pretraining the context length is extended from 2k to 8k tokens with a RoPE value of 130k and a mixture with 40% long documents (Section 4.6).
- Post-training is supervised fine-tuning on SmolTalk, a new instruction-following dataset combining MagPie-Ultra with specialized datasets, for 2 epochs, then direct preference optimization on [[UltraFeedback]] for 2 epochs with beta 0.5, which gives the instruct model (Sections 5.1-5.3).
- SmolLM2 outperforms other small language models of its size, including Qwen2.5-1.5B and Llama3.2-1B, on the evaluated knowledge and reasoning benchmarks (Abstract, Section 4.7, Section 5.4).
- The smaller SmolLM2-360M and SmolLM2-135M share the architecture of the 1.7B model but use grouped-query attention, and were trained with the WSD scheduler at a learning rate of 3e-3 (Section 6).

## Limits

- The report is a preprint on arXiv; no venue is recorded for it.
- It does not state the number of key-value heads of the 1.7B model, the head dimension, the placement of the normalization layers, whether queries and keys are normalized, the residual connections, or the training precision. The model card of the released weights states the training precision, bfloat16, and the released configuration states the number of key-value heads, 32; the remaining four are stated by no source.
- The architecture table of Appendix A gives the sequence length of 2,048 before the context extension to 8k tokens; it does not give the released `config.json` keys such as `max_position_embeddings` or `rope_theta`, which the released configuration sets to 8,192 and 130,000.
- It reports benchmark scores only; it gives no theoretical result.
