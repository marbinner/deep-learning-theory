---
type: paper
title: "Lost in the Middle: An Emergent Property from Information Retrieval Demands in LLMs"
authors:
  - Nikolaus Salvatore
  - Hao Wang
  - Qiong Zhang
year: 2025
venue: arXiv preprint
arxiv: "2510.10276"
summary: Trains GPT-2 and Llama-3.2 from scratch on free recall and running span tasks, finding the lost-in-the-middle curve emerges from joint training, with primacy tied to causal architecture and attention sinks.
review: draft
---

## What it shows

- Trains GPT-2 Small, GPT-2 Large and Llama-3.2 1B from scratch on memory tasks over lists of 64 random nouns: free recall imposes a uniform long-term retrieval demand, running span imposes an end-weighted short-term demand, and combined training imposes both (Section 2.1 and 2.2).
- Free recall yields a primacy effect, running span yields recency, and joint training yields a U-shaped serial position curve in the GPT-2 models; Llama-3.2 1B stays near ceiling on recall but its probability of first recall shows initiation from both ends, and larger models show a reduced or absent curve (Section 3.1, Figure 3).
- An autoregressive RNN seq2seq model trained on free recall shows primacy, while a bidirectional T5 encoder–decoder shows a flat recall curve and uniform first-recall probability; the authors read this as evidence that causal or autoregressive processing together with the uniform demand is needed for primacy (Section 3.2, Figure 4).
- Disrupting attention-sink heads by layer dropout removes the primacy effect and lowers recall on the free recall and combined tasks, while leaving running span accuracy largely unchanged; in the combined task GPT-2 Small and Large lose the U-shape (Section 3.3, Figure 5).
- Masked sequence completion with uniformly, recency-weighted or combined sampled masked spans reproduces the primacy, recency and U-shaped patterns, and attention-sink disruption again affects the uniform and combined conditions but not the recency condition (Section 3.4, Figure 6).
- The authors conclude that lost-in-the-middle behavior can arise as an adaptation to mixed long-term and short-term retrieval demands during training, shaped by architecture, attention sinks and model scale (Sections 4 and 5).

## Limits

The experiments train small models from scratch on synthetic lists of 64 items for 25 epochs and do not use natural-text pretraining or multi-document question answering. The attention-sink intervention ablates whole attention layers selected by a threshold on mean attention to a token, rather than editing a single mechanism, and the larger Llama model is near ceiling and shows a much weaker effect. The paper does not measure relevance-dependent attention on documents or test the positional-attention-bias mechanism of the conjecture against its account.
