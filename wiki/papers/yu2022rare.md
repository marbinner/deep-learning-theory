---
type: paper
title: "Rare Tokens Degenerate All Tokens: Improving Neural Text Generation via Adaptive Gradient Gating for Rare Token Embeddings"
authors: ["Sangwon Yu", "Jongyoon Song", "Heeseung Kim", "Seong-min Lee", "Woo-Jong Ryu", "Sungroh Yoon"]
year: 2022
venue: "Proceedings of the 60th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pp. 29-45"
arxiv: "2109.03127"
doi: 10.18653/v1/2022.acl-long.3
summary: "Traces tied word-embedding anisotropy to rare-token gradients: freezing the rare embeddings keeps the matrix isotropic, and gating their gradients improves generation."
review: draft
---

## What it shows

- Empirically, in transformers with tied input embedding and output softmax weights, the degeneration of the rare token embeddings into a narrow cone comes first and draws the rest with it: freezing the rare 20% of the vocabulary at initialization for the whole run keeps the isotropy measure I(W) of the tied matrix at 0.739 instead of 0.293, with frequent-token perplexity unchanged or better, and whenever training of the rare embeddings begins I(W) of every group falls steeply (Sections 3.1 to 3.2, Table 1, Figure 2).
- The degeneration of a rare embedding is traced to one part of the gradient of the negative log-likelihood, the part that pushes the rare embedding away from the hidden states whose next token is not rare (Section 3.3); the paper's proposed fix, adaptive gradient gating (AGG), gates that part of the gradient and improves perplexity and downstream generation over MLE, MLE-CosReg and softmax calibration (Sections 4 and 5).

## Limits

- The experiments are on transformer decoders of 6 layers trained from scratch on WikiText-103 and on 6-layer and larger transformers on other corpora for the downstream tasks; the analysis of the gradient (Section 3.3) is a heuristic account, not a theorem.
- The measure of isotropy I(W) is taken from earlier work (Arora et al. 2016; Mu and Viswanath 2018), which has no note in this wiki; this page relies only on its quoted definition.
- The link the paper draws between anisotropy and worse generation is correlational: freezing or gating the rare embeddings improves both at once, without isolating anisotropy as the cause.

## What this note holds

The text is arXiv's rendering of 2109.03127; the venue and pages come from the record `https://doi.org/10.18653/v1/2022.acl-long.3` of the DOI, which is the ACL Anthology entry of the ACL 2022 proceedings, and match the journal reference on the arXiv record.