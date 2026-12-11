---
type: paper
title: "BitNet b1.58 2B4T Technical Report"
authors: [Shuming Ma, Hongyu Wang, Shaohan Huang, Xingxing Zhang, Ying Hu, Ting Song, Yan Xia, Furu Wei]
year: 2025
venue: "arXiv preprint"
arxiv: "2504.12285"
summary: Introduces BitNet b1.58 2B4T, a 2-billion-parameter native 1-bit language model trained from scratch on 4 trillion tokens, and reports benchmark performance comparable to full-precision models of similar size.
review: draft
---

## What it shows

- Introduces BitNet b1.58 2B4T, the first open-source native 1-bit large language model at the 2-billion-parameter scale, trained from scratch on 4 trillion tokens (Abstract and Section 1).
- Describes the architecture: standard transformer linear layers replaced by BitLinear layers with ternary weights $\{-1,0,+1\}$ quantized by the absolute mean, 8-bit per-token activation quantization by the absolute maximum, subln normalization, squared ReLU in the feed-forward blocks, rotary position embeddings, no bias terms, and the LLaMA 3 tokenizer with a vocabulary of 128,256 (Section 2).
- Reports the three training stages, pre-training, supervised fine-tuning and direct preference optimization, with a two-stage cosine learning-rate schedule and a two-stage weight-decay schedule that reaches a peak of $0.1$ and is then set to zero (Sections 3.1, 3.2 and 3.3).
- Evaluates the instruction-tuned model on language-understanding, knowledge, reading-comprehension, mathematics, code, instruction-following and conversation benchmarks, and reports an average of 54.19 against 55.23 for Qwen2.5 1.5B, with a non-embedding decoding memory of 0.4 GB and a CPU latency of 29 ms (Table 1 and Section 4).
- Reports an average of 55.01 in Table 2 against 52.15 for GPTQ and 51.17 for AWQ, and an average of 60.68 in Table 3 against 50.76 for the best other model; it is not best on every benchmark, being below both quantized Qwen versions on MMLU (53.17 against 58.06 and 57.43), below Llama3-8B-1.58 on HellaSwag (68.44 against 68.56) and below OLMo-Bitnet-1B on TruthfulQA (45.31 against 49.05) (Tables 2 and 3).
- Releases the model weights on Hugging Face and inference code for GPU and CPU (Abstract, Section 5).

## Limits

- The report gives the parameter count only as 2 billion and does not list the layer count, width, attention heads or context length in its text; those numbers are read from the published configuration file of the released weights.
- It does not name the optimizer, batch size or training precision.
- The evaluation is of the instruction-tuned model on the benchmarks of Table 1, not of the base model, and the report gives no training curves or ablation of the architectural choices.