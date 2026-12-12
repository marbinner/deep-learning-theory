---
type: paper
title: "Deep Contextualized Word Representations"
authors: [Matthew E. Peters, Mark Neumann, Mohit Iyyer, Matt Gardner, Christopher Clark, Kenton Lee, Luke Zettlemoyer]
year: 2018
venue: "Proceedings of the 2018 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, Volume 1 (Long Papers), 2227–2237"
arxiv: "1802.05365"
doi: 10.18653/v1/N18-1202
summary: Introduces ELMo, word representations computed as a task-specific weighted sum of the layers of a two-layer bidirectional LSTM language model, and reports state of the art on six NLP tasks when they are added to existing models.
review: draft
---

## What it shows

- Introduces ELMo (Embeddings from Language Models), a representation of each token computed from all $2L+1$ internal states of an $L$-layer bidirectional language model, combined for each downstream task as a softmax-weighted sum scaled by a learned parameter $\gamma$ (Section 3.2, Eq. 1).
- Pre-trains the bidirectional language model with a coupled forward and backward objective on the 1B Word Benchmark for 10 epochs, using two biLSTM layers of 4096 units with 512-dimensional projections, character convolutions, and a residual connection from the first layer to the second (Sections 3.1 and 3.4).
- Finds that using all biLM layers instead of just the top layer improves development performance on SQuAD, SNLI and SRL, and that the lower layers represent syntactic information better while the higher layers represent semantic information better, in a nearest-neighbour word-sense-disambiguation evaluation and a linear part-of-speech probe (Sections 5.1 and 5.3).
- Reports that adding ELMo to existing models establishes a new state of the art on six tasks — SQuAD, SNLI, SRL, coreference, NER and SST-5 — with relative error reductions from 6% to 20% (Section 4, Table 1).

> [!notation]
> - $\gamma$ — the scalar that the task model learns to scale the combined ELMo vector.

## Limits

The language model is a two-layer biLSTM trained on English text, and the representation is a linear combination of its layers; the paper reports no result for a model of another architecture or for a language other than English. The layer weights and $\gamma$ are learned anew for each downstream task, so the paper's comparisons are between the combinations it tried on the tasks it reports, not a claim that the weighting transfers. The paper reports the biLM's average forward and backward perplexity on the 1B Word Benchmark as 39.7 after 10 epochs.