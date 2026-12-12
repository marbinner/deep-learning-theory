---
type: paper
title: "Character-Level Language Modeling with Deeper Self-Attention"
authors:
  - "Rami Al-Rfou"
  - "Dokook Choe"
  - "Noah Constant"
  - "Mandy Guo"
  - "Llion Jones"
year: 2019
venue: "Proceedings of the AAAI Conference on Artificial Intelligence 33 (AAAI 2019)"
arxiv: "1808.04444"
doi: "10.1609/aaai.v33i01.33013159"
summary: Trains a 64-layer transformer with auxiliary losses for character-level language modelling, reaching 1.06 bits per byte on enwik8, and describes enwik8 as 100M bytes of unprocessed Wikipedia text with 205 unique bytes.
review: draft
---

## What it shows

- Trains a deep transformer with fixed context, 64 layers in the largest model, and auxiliary losses at intermediate layers and sequence positions, and reports 1.13 bits per character on text8 and 1.06 on enwik8 (Abstract, Section 4 and Table 3).
- Describes enwik8 as 100M bytes of unprocessed Wikipedia text, including markup and non-Latin characters, with 205 unique bytes, and splits it into 90M, 5M and 5M bytes for training, development and test (Section 3).

## Limits

- It uses enwik8 and does not introduce it: it cites Mahoney's Large Text Compression Benchmark of 2009 for the data and reports no compression result (Section 3).
- The 1.06 result is bits per byte on enwik8 and is not compared with the Hutter Prize records (Section 4).
