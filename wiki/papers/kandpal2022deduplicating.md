---
type: paper
title: "Deduplicating Training Data Mitigates Privacy Risks in Language Models"
authors:
  - "Nikhil Kandpal"
  - "Eric Wallace"
  - "Colin Raffel"
year: 2022
venue: "International Conference on Machine Learning (ICML), 2022"
arxiv: "2202.06539"
summary: "Shows that the rate at which language models regenerate a training sequence grows superlinearly with its duplication count, and that models trained on deduplicated data emit about twenty times less training data."
review: draft
---

## What it shows

- On language models of 117M to 1.5B parameters trained on web-scraped corpora, the expected number of generations of a training sequence grows superlinearly with its duplication count in the training data: a sequence present 10 times is generated on average about 1,000 times more often than one present once, and sequences that are not duplicated are very rarely regenerated (Section 1, Figure 1).
- The three membership-inference scores of Carlini et al. (2021) are correlated with duplication count: their area under the ROC curve is high for sequences duplicated many times but close to chance (0.50) for sequences that appear once in the training data, and the true positive rate at a false positive rate of 0.1% for the Reference Model score is 0.60 for heavily duplicated sequences against 0.10 for sequences that appear once (Section 4, Figure 7).
- Comparing the 1.5B-parameter models of Lee et al. (2021) trained on C4 and on a version of C4 with exact duplicates removed, the deduplicated model emits about 20 times less training data, and deduplication weakens the zlib and Lowercase membership-inference scores while leaving the Reference Model score nearly unchanged (Section 5, Table 1).
- The regeneration rate of training sequences increases over the course of training, and performing additional epochs has a multiplicative effect that is roughly uniform across all duplication levels (Section 3, Figure 6).

## Limits

- Duplicates are defined as exactly matching sequences; the paper says that near-duplicates and semantic duplicates are an open problem it does not study (Section 6).
- The membership-inference results concern the attack of Carlini et al. (2021) on GPT-2-class models; the paper does not measure attacks on aligned chat models or on closed models.
- The comparison of deduplicated and non-deduplicated models reuses the 1.5B-parameter models of Lee et al. (2021) rather than training new ones, so the two models differ in the training corpus only (Section 5).