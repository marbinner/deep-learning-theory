---
type: paper
title: "Prefix-Tuning: Optimizing Continuous Prompts for Generation"
authors: [Xiang Lisa Li, Percy Liang]
year: 2021
venue: "Proceedings of the 59th Annual Meeting of the Association for Computational Linguistics and the 11th International Joint Conference on Natural Language Processing (Volume 1: Long Papers), ACL-IJCNLP 2021"
arxiv: "2101.00190"
doi: 10.18653/v1/2021.acl-long.353
summary: "Prefix-tuning: the language model is frozen and a sequence of continuous task-specific vectors, prepended at every layer, is optimized; it matches fine-tuning on table-to-text and beats it in low-data and extrapolation settings."
review: draft
---

## What it shows

- Defines prefix-tuning: the language model parameters stay fixed and a trainable matrix of prefix activations is prepended to the sequence, so that later tokens attend to it as if it were "virtual tokens"; only the prefix is trained (Sections 4.1 and 4.2).
- Reports that prefix-tuning with 0.1% of the parameters is comparable to full fine-tuning on three table-to-text datasets with GPT-2, and slightly below it on XSUM summarization with BART (Sections 6.1 and 6.2, Tables 1 and 2).
- Reports that it outperforms fine-tuning in low-data settings (training sizes from 50 to 500) and extrapolates better to topics unseen in training (Sections 6.3 and 6.4).
- Reports a chain of increasing expressiveness, from the paper's point of view: discrete prompting is bounded above by the embedding-only ablation, which is itself below prefix-tuning, and tuning only the embedding layer reaches 48.1-62.2 BLEU on E2E against 69.7 for the full prefix (Section 7.2, Table 4).
- Reports that performance rises with prefix length up to a threshold (200 for summarization, 10 for table-to-text) and then drops slightly, which the authors read as overfitting (Section 7.1, Figure 4).

## Limits

- Every claim is an experiment on GPT-2 (MEDIUM and LARGE) and BART-LARGE; the paper proves nothing. The chain of expressiveness in Section 7.2 is a comparison of measurements, not a theorem.
- The reason why frozen weights help extrapolation is stated to be an open question (Section 8.3).
