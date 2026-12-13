---
type: paper
title: "YaRN: Efficient Context Window Extension of Large Language Models"
authors: [Bowen Peng, Jeffrey Quesnelle, Honglu Fan, Enrico Shippole]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2309.00071"
summary: Introduces YaRN, which extends the context window of a rotary-embedding language model by scaling its rotary angles unevenly across dimensions and dividing the attention logits by a temperature.
review: draft
---

## What it shows

- Introduces YaRN (Yet another RoPE extensioN method), defined as the combination of the "NTK-by-parts" interpolation of the rotary angles and a temperature on the attention logits before the softmax; it reports that the method extends the context window with $10$ times fewer tokens and $2.5$ times fewer training steps than previous methods (Abstract, Section 3.3, Definition 2).
- Gives the "NTK-by-parts" interpolation: the angles of dimensions whose wavelength is above the trained context length are scaled by the full factor `1/s`, those whose wavelength is below a second, shorter threshold are left unchanged, and the dimensions in between are interpolated by a ramp between two thresholds, which the paper writes `\alpha` and `\beta`, and finds `\alpha = 1` and `\beta = 32` for the Llama family (Section 3.2, Definition 1, Eqs. (10)-(13)).
- Recommends the temperature `\sqrt{1/t} = 0.1\ln(s) + 1` for LLaMA and Llama 2, fitted at the lowest perplexity against the scale factor `s` on LLaMA 7B to 65B without fine-tuning (Section 3.3, Eq. (15)).
- Fine-tunes Llama 2 7B and 13B on 64k-token PG19 chunks with `s = 16` and `s = 32`, the second from the checkpoint of the first for 200 further steps, and reports sliding-window perplexity on ten 128k Proof-pile documents that stays finite at 131072 tokens for the `s = 32` models and reaches $>10^{1}$ for the `s = 16` models (Section 4.1, Section 4.2, Table 1).
- Reports that YaRN has lower perplexity than position interpolation, "NTK-aware" and "NTK-by-parts" interpolation on fine-tuned and non-fine-tuned models at the same training budget (Section 4.2, Figure 3, Table 5).
- Reports higher passkey-retrieval accuracy than the other interpolation methods on the 32k LLaMA 7B models at prompt lengths from 2k to 32k (Section 4.3, Figure 3), and minimal degradation on the Hugging Face Open LLM benchmark suite relative to the Llama 2 baselines (Section 4.4, Tables 2 and 3).
- Reports the training time in A100-hours of the YaRN models beside those of earlier extensions (Section 4.5, Table 4).

## Limits

- The extended models are LLaMA 7B and Llama 2 7B and 13B fine-tuned on PG19 chunks of 64k tokens (32k for the LLaMA 7B ablations); the paper reports no extended model larger than 13B (Section 4.1).
- The paper states that the two thresholds `\alpha` and `\beta` should be tuned on a case-by-case basis and gives the values it found for the Llama family only (Section 3.2).
- The temperature formula is fitted on LLaMA models without fine-tuning, and the paper says that the same values also "apply fairly well" to Llama 2 (Section 3.3).
- The "NTK-aware", "Dynamic NTK" and "NTK-by-parts" interpolations that YaRN builds on are, in the paper's words, previous unpublished works, and the paper presents itself as making a complete account of them (Section 1).
