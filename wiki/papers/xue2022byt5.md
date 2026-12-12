---
type: paper
title: "ByT5: Towards a Token-Free Future with Pre-trained Byte-to-Byte Models"
authors: [Linting Xue, Aditya Barua, Noah Constant, Rami Al-Rfou, Sharan Narang, Mihir Kale, Adam Roberts, Colin Raffel]
year: 2022
venue: "Transactions of the Association for Computational Linguistics 10, 291–306"
arxiv: "2105.13626"
doi: 10.1162/tacl_a_00461
summary: Introduces ByT5, a token-free encoder-decoder transformer on raw UTF-8 bytes with a byte vocabulary, byte-span corruption of mean length 20 and a three-times-deeper encoder, released at five sizes parameter-matched with mT5.
review: draft
---

## What it shows

- A standard Transformer (the T5 framework) can process byte sequences with minimal modification, and the resulting byte-level models are competitive with token-level ones on a diverse set of English and multilingual tasks, despite being pre-trained on 4x less text (Sections 3, 4; the abstract).
- The changes from mT5 are: UTF-8 bytes embedded directly with a vocabulary of 256 byte values plus 3 special IDs, no text preprocessing; span corruption over byte spans of mean length 20 instead of 3 subword tokens, reusing the final 100 byte IDs as sentinels; and an encoder three times the depth of the decoder (Section 3.1).
- The five released sizes (Small to XXL) are parameter-matched with mT5, moving the parameters out of the vocabulary matrix (0.02–0.3% of parameters) into wider and deeper transformer layers with a `d_ff`/`d_model` ratio of about 2.5 (Section 3.2, Table 1).
- ByT5 outperforms mT5 at model sizes under 1 billion parameters, on generative tasks, on multilingual tasks with in-language labels, on word-level tasks sensitive to spelling and pronunciation, and under various kinds of synthetic noise, and slightly underperforms on English classification above 1 billion parameters (Section 4, Section 5, Section 8).
- Byte-level encoder-decoder models benefit from a heavier encoder: with `d_model` and `d_ff` matched to mT5-Large, 36/12 encoder/decoder layers beat 24/24 and 12/36 on three tasks, and the same 36/12 switch also helps mT5, but by a much smaller margin (Section 6.2, Table 8).

## Limits

The comparisons are against the paper's own parameter-matched mT5 baselines and its own fine-tuning procedure; the speed numbers (about 1.2x more pre-training operations per sequence, up to 10x slower inference in the worst case) are measured on TPUv3 hardware with sequence length 1024 (Section 7). The pre-training is on mC4 only, without the supervised multi-task mixture of T5, and the paper does not report the pre-training data volume in tokens for the released models beyond the sequence length, the batch of $2^{20}$ tokens and 1 million steps (Section 3.1).
