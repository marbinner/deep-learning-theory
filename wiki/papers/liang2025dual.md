---
type: paper
title: "Dual Debiasing for Noisy In-Context Learning for Text Generation"
authors: [Siqi Liang, Sumyeong Ahn, Paramveer S. Dhillon, Jiayu Zhou]
year: 2025
venue: "Findings of the Association for Computational Linguistics: ACL 2025"
arxiv: "2506.00418"
summary: Proposes a dual-debiasing Sample Cleanliness Score that detects noisy demonstrations for in-context text generation without trusted labels, including at high noise rates.
review: draft
---

## What it shows

- Identifies intrinsic bias from the language model's prior probability of an annotation and extrinsic bias from domain-specific differences in the model's knowledge, which make raw per-token negative log-likelihood unreliable for detecting noisy demonstrations (Sections 3.1 and 3.3).
- Defines a Sample Cleanliness Score that divides an estimate over synthesized neighboring annotations by the intrinsic-debiased per-token loss, and uses a two-component Gaussian mixture to identify and remove likely noisy demonstrations (Sections 3.2–3.4).
- Reports that restricting retrieval to the detected clean subset improves in-context generation over noisy retrieval on four datasets across relevant and irrelevant noise and Random, TopK and DPP retrievers, with performance comparable to a clean corpus even at noise rates up to 0.8 (Abstract, Sections 3.4 and 4.2, Table 1).
- Notes that with no ground-truth annotation and two observed annotations for one input, the intrinsic-debiased per-token loss can order which annotation mismatches the input more, though the main experiments have one annotation per query and do not test ranking annotators or overlapping demonstration sets (Sections 3.2 and 3.3).

## Limits

The method uses a language model's own likelihoods and synthetic neighbor annotations, so it depends on the model's prior and on the quality of the neighborhood estimate. It is tested on text generation with a single annotation per query and noise injected independently, not on several demonstrators whose overlapping labels could reveal their relative reliability. The paper assumes the score is comparable across samples after debiasing but offers no identifiability guarantee for error rates.
