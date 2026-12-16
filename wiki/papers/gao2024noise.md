---
type: paper
title: "On the Noise Robustness of In-Context Learning for Text Generation"
authors: [Hongfu Gao, Feipeng Zhang, Wenyu Jiang, Jun Shu, Feng Zheng, Hongxin Wei]
year: 2024
venue: "Advances in Neural Information Processing Systems (NeurIPS) 2024"
arxiv: "2405.17264"
summary: Shows that noisy annotations severely degrade in-context text generation, and proposes Local Perplexity Ranking to replace high-perplexity demonstrations with semantically close alternatives.
review: draft
---

## What it shows

- Defines irrelevant and relevant label noise for text-generation demonstrations and evaluates in-context learning on six generation tasks with Llama2-7B-Chat under noise rates of 20%, 40% and 60% (Sections 2.2 and 3).
- Finds that both noise types degrade performance, that more demonstrations do not help and can hurt, and that TopK and DPP selection do not remove the degradation (Section 3, Figure 1).
- Decomposes perplexity into inherent and matching components and proposes Local Perplexity Ranking (LPR), which ranks each candidate against its nearest neighbors in token space and replaces candidates with a relatively high perplexity by a lower-perplexity neighbor (Section 4).
- Reports that LPR improves Random, TopK and DPP selection on six generation tasks across models including Llama2-7B-Chat, Llama2-13B-Chat, Mistral-7B and OPT-6.7B; on SCIQ with 60% irrelevant noise it raises TopK exact match from 29.31 to 48.06 (Section 5, Tables 2 and 3).

## Limits

LPR assumes that clean annotations are the majority in the annotated dataset and that semantically similar examples share the same inherent perplexity; it uses the model's own perplexity and does not infer which annotator or label source is reliable. The work treats noise as a property of individual demonstrations, not as overlap among several noisy sources, and the paper notes the limitation of assuming a clean majority under high noise.
