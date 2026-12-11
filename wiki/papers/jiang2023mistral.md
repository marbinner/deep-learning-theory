---
type: paper
title: "Mistral-7B"
authors:
  - Albert Q. Jiang
  - Alexandre Sablayrolles
  - Arthur Mensch
  - Chris Bamford
  - Devendra Singh Chaplot
  - Diego de las Casas
  - Florian Bressand
  - Gianna Lengyel
  - Guillaume Lample
  - Lucile Saulnier
  - Lélio Renard Lavaud
  - Marie-Anne Lachaux
  - Pierre Stock
  - Teven Le Scao
  - Thibaut Lavril
  - Thomas Wang
  - Timothée Lacroix
  - William El Sayed
year: 2023
venue: "arXiv preprint, arXiv:2310.06825"
arxiv: "2310.06825"
url: https://arxiv.org/abs/2310.06825
summary: The technical report of Mistral 7B, a 7-billion-parameter transformer language model with grouped-query attention and sliding-window attention, released with open weights.
review: draft
---

The technical report of [[Mistral 7B]], the 7-billion-parameter language model that Mistral AI released under the Apache 2.0 licence. It gives the architecture in one table and describes the three changes that the model makes to the Llama architecture: sliding-window attention, a rolling buffer cache for it, and pre-fill and chunking at inference. It reports benchmark results against Llama 2 and a fine-tuned chat variant, and it discloses no pretraining data, token count, optimizer or batch size.

## What it shows

- Mistral 7B is a 7-billion-parameter transformer language model with 32 layers, a width of 4096, a feed-forward width of 14,336, 32 query heads of dimension 128, 8 key and value heads, a vocabulary of 32,000 tokens, a sliding window of 4096 tokens and a context length of 8192 (Table 1).
- Sliding-window attention restricts each layer to the 4096 previous positions, so that a hidden state reaches back by the window size times the number of layers, about 131K tokens at the last layer (Section 2, Figure 1).
- A rolling buffer cache stores the keys and values of a position in a cache of the window's size, which reduces the cache memory by 8x at a sequence length of 32k tokens (Section 2, Figure 2).
- Mistral 7B beats Llama 2 13B on eleven of the twelve benchmarks of Table 2 and is below it on the twelfth, NaturalQuestions (28.8% against 29.0%); the report says that it outperforms Llama 1 34B on most benchmarks. A model fine-tuned on publicly available instruction datasets, Mistral 7B – Instruct, scores 6.84 on MT-Bench against 6.65 for Llama 2 13B Chat (Sections 3 and 4, Tables 2 and 3).

## Limits

- The report gives no pretraining data, no number of training tokens, and no optimizer, learning-rate schedule, batch size or numerical precision.
- The report gives the architecture in a table of nine numbers and does not say where the normalization stands, what the activation is, or how the feed-forward block is built; those are read from the configuration file and the published index of the released weights.
- The title is written `Mistral-7B` here, with a hyphen, because the catalogue entry of the model has the name `Mistral 7B` and the wiki rejects two notes with one name; arXiv renders the title as `Mistral 7B`, and `dlt verify` compares the two and passes.
- The benchmark numbers are run with the authors' own evaluation pipeline, and the comparison models are re-evaluated by them; the report also cites an independent human evaluation on llmboxing.com, in which the outputs of Mistral 7B were preferred 5020 times to 4143 for Llama 2 13B (Section 4).
