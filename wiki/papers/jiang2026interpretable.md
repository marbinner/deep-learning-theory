---
type: paper
title: "Interpretable Embeddings with Sparse Autoencoders: A Data Analysis Toolkit"
authors: [Nick Jiang, Xiaoqing Sun, Lisa Dunlap, Lewis Smith, Neel Nanda]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026"
arxiv: "2512.10092"
summary: Uses the latents of a sparse autoencoder as interpretable embedding dimensions to diff datasets and model outputs, and finds bigger and more reliable differences between model outputs than LLM baselines at lower cost.
aliases: ["Jiang et al. 2026"]
review: draft
---

## What it shows

- Proposes SAE embeddings: the dimensions of a sparse autoencoder's latents, used as interpretable embedding dimensions for data analysis, and applies them to diffing, correlation finding, clustering and retrieval (Section 3).
- Diffs two datasets by subtracting the frequency of each latent across them and surfacing the latents with the largest frequency difference; on a movie-genre dataset and a one-model-different-tones dataset, the top latents recover the known differences with a surface-similarity score of 0.75 and 0.8 against ground truth (Section 4.1).
- Diffs model outputs on shared prompts, comparing frontier models over three axes: one model family against others, a finetuned model against its base, and an evaluation prompt against the default prompt. SAE hypotheses have a higher average judge-verified frequency difference than the two LLM baselines the paper constructs from Dunlap et al. (2025) and capture more granular features, and the baselines cost 2-8x more tokens (Section 4.1, Figure 2).
- Tracks characteristics that increase over the generations of five OpenAI models, GPT-3.5-turbo to GPT-5, on 1k chat prompts, and finds behaviours that appear suddenly or gradually, such as personalized follow-ups from GPT-4.1 on (Section 5.1).
- Finds in Tulu-3's supervised fine-tuning data a correlation between math, lists and LaTeX features of prompts and "hope" features of responses, and shows that Tulu-3 learned to say "I hope it is correct" on such prompts, a correlation the LLM baseline did not find (Section 5.2).

## Limits

The method is sensitive to the latents the sparse autoencoder learns, which depend on its training data and affect the hypothesis space, and to feature absorption (Section 6). SAEs are not optimized for similarity as dense embeddings are, and remain more computationally costly. The comparison with LLM baselines is against two constructed baselines following Dunlap et al., not against every method that could surface a difference (Sections 4.1 and D.1). The hypotheses are verified by an LLM judge, and the ground-truth evaluation is by a GPT-5 surface-similarity score (Section 4.1).
