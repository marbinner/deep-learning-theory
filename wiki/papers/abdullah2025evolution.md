---
type: paper
title: "Evolution of Meta's LLaMA Models and Parameter-Efficient Fine-Tuning of Large Language Models: A Survey"
authors: [Abdulhady Abas Abdullah, Arkaitz Zubiaga, Seyedali Mirjalili, Amir H. Gandomi, Fatemeh Daneshfar, Mohammadsadra Amini, Alan Salam Mohammed, Hadi Veisi]
year: 2025
arxiv: "2510.12178"
venue: "arXiv preprint"
aliases: ["Evolution of meta's llama models and parameter-efficient fine-tuning of large language models: a survey", "Abdullah et al. 2025 Llama survey"]
summary: A survey of Meta's LLaMA models from LLaMA 1 to LLaMA 4 and of the parameter-efficient fine-tuning methods applied to them.
review: draft
---

## What it shows

- Llama 4 Scout and Llama 4 Maverick were released in April 2025, both with 17 billion active parameters in a sparse mixture-of-experts architecture; Scout has 16 experts and a context of 10 million tokens (Section 2.1 and Table 1).
- Llama 4 introduces mixture-of-experts layers in a Switch Transformer-style block, and its pre-training fuses text, image and video inputs early through a MetaCLIP-based vision encoder trained alongside a frozen Llama backbone (Sections 2.2 and 5).
- Llama 4 pre-training uses more than 30 trillion tokens in 200 languages; FP8 precision was used for the Behemoth variant, and a mid-training phase extends the context to 10 million tokens for Llama 4 Scout (Section 5).
- Llama 4 is post-trained with supervised fine-tuning and direct preference optimization (Section 2.2 and Figure 4).

## Limits

- This is a secondary source: its Llama 4 details are drawn from Meta's announcement [6], and it does not give the depth, width, head counts, expert width, tokenizer size, optimizer or learning-rate schedule of Llama 4 Scout.
- It describes the shared expert and the 128 routed experts in the paragraph about Llama 4 Maverick, and gives Scout's 16 experts without saying how many of them are shared.
- Its sentence that the Llama 4 models "effectively" have trillions of parameters describes the family, not Scout's 109 billion total parameters.

## See also

- [[meta2025llama4]] — Meta's announcement, which the survey cites.
- [[meta2025llamascout]] — the model card of Llama 4 Scout.
