---
type: paper
title: "Deduplicating Training Data Makes Language Models Better"
authors:
  - "Katherine Lee"
  - "Daphne Ippolito"
  - "Andrew Nystrom"
  - "Chiyuan Zhang"
  - "Douglas Eck"
  - "Chris Callison-Burch"
  - "Nicholas Carlini"
year: 2022
venue: "Annual Meeting of the Association for Computational Linguistics (ACL), 2022"
arxiv: "2107.06499"
summary: "Shows that common language-modeling datasets contain many near-duplicate examples and long repeated substrings, and that deduplicating them reduces verbatim memorization about tenfold without hurting perplexity."
review: draft
---

## What it shows

- All four datasets studied, C4, RealNews, LM1B and Wiki-40B, contain near-duplicate examples and exact repeated substrings; in C4, 7.18% of tokens are part of an exact duplicate 50-token substring, and one 61-word sentence occurs 61,036 times (Sections 5.1 and 5.2, Tables 2 and 3).
- Two deduplication tools are proposed: exact substring matching over a suffix array, and approximate whole-document matching with MinHash (Sections 4.1 and 4.2).
- On 100,000 unprompted generations of 1.5B-parameter models trained on C4, over 1% of emitted tokens are part of a 50-token sequence copied from the training data for the original dataset, against about 0.1% for either deduplicated dataset, a reduction of about tenfold (Section 6.2, Table 4).
- With a 32-token prompt from a duplicated training example, the original model reproduces the ground-truth continuation over 40% of the time; both deduplicated models still copy more often from duplicated prompts than from unique ones (Section 6.2, Figure 3).
- Deduplication does not hurt perplexity: models trained on deduplicated C4 have no worse validation perplexity, and exact-substring deduplication lowers the XL model's perplexity on Wiki-40B by almost 3 points (Section 6.1).

## Limits

- The generation experiments use top-`k` sampling with `k = 50` and models of 1.5B parameters; the paper does not measure larger models or chat models.
- Deduplication is not complete: exact-substring matching removes a 50-token substring from one of two examples, and near-duplicate matching uses an edit-similarity threshold of 0.8, so some duplicates remain (Section 4).
- The paper does not distinguish sensitive from innocuous memorized text and treats every generation that closely matches the training set as problematic (Section 7).
- The authors note that some tasks require memorization and that removing duplicate substrings can remove attribution while leaving the content (Section 7).
