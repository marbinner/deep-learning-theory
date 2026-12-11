---
type: paper
title: "GQA: Training Generalized Multi-Query Transformer Models from Multi-Head Checkpoints"
authors: [Joshua Ainslie, James Lee-Thorp, Michiel de Jong, Yury Zemlyanskiy, Federico Lebrón, Sumit Sanghai]
year: 2023
venue: "Proceedings of the 2023 Conference on Empirical Methods in Natural Language Processing"
arxiv: "2305.13245"
doi: 10.18653/v1/2023.emnlp-main.298
summary: Introduces grouped-query attention, which shares one key and one value head among a group of query heads, and a recipe that uptrains a multi-head checkpoint into it with a small fraction of the original pre-training compute.
review: draft
---

## What it shows

- Defines grouped-query attention: the query heads are divided into groups, each of which shares one key head and one value head, so that one group is multi-query attention and as many groups as heads is multi-head attention (Section 2.2).
- Proposes uptraining: the key and value projection matrices of a multi-head checkpoint are mean-pooled into one per group, and the model is then pre-trained for a proportion of its original steps (Section 2.1); with a proportion of 0.05 this took about 600 TPUv3 chip-days (Section 3.1).
- Reports on T5 Large and XXL that uptrained GQA with 8 groups on XXL reaches an average dev score of 47.1 against 47.2 for multi-head XXL and 46.6 for multi-query XXL, at 0.28 s per sample against 1.51 s and 0.24 s (Table 1, Section 3.2).
- Reports in ablations that mean pooling beats taking the first head and random initialization for the conversion, that both multi-query and grouped-query gain from 5% uptraining with diminishing returns from 10%, and that 8 groups were selected as a favorable middle ground in inference time (Section 3.3).
- Applies multi-query and grouped-query attention to the decoder self-attention and cross-attention of T5, and not to the encoder self-attention (Sections 2.2 and 3.1).

## Limits

- The experiments are on encoder-decoder T5 models only; the paper says it does not compare its grouped-query model with one trained from scratch, so the relative quality of uptraining and training from scratch is not known (Limitations).
- Quality is measured by ROUGE on summarization and by BLEU and F1 on translation and question answering, and the paper says ROUGE is a flawed evaluation (Limitations).
- The appendix reports that multi-query attention trained from scratch suffered loss spikes and diverged when fine-tuned on long-input tasks, while uptrained grouped-query models appeared stable; the paper says it did not investigate the cause (Appendix A).
- The paper gives no theoretical account of why an intermediate number of groups recovers the quality of multi-head attention.
