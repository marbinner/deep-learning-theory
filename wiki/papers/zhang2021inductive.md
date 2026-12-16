---
type: paper
title: "On the Inductive Bias of Masked Language Modeling: From Statistical to Syntactic Dependencies"
authors:
  - "Tianyi Zhang"
  - "Tatsunori B. Hashimoto"
year: 2021
venue: "Proceedings of the 2021 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, 5131–5146"
arxiv: "2104.05694"
doi: 10.18653/v1/2021.naacl-main.404
summary: "Shows that generic uniform masks, not only cloze-like masks, drive masked language model gains, links masked prediction to Gaussian graphical model structure learning, and extracts syntactic dependencies from conditional mutual information."
review: draft
---

## What it shows

- Constructs cloze-like masks from task-specific lexicons for SST-2, Hyperpartisan and AGNews, and finds that second-stage pre-training with uniform random masks outperforms no second-stage pre-training (Vanilla) and comes closer to no-cloze than to cloze masks, so cloze-like reductions alone do not explain the gains (Section 5.1, Figure 5).
- Models a sequence as a Gaussian graphical model with a shared latent variable that affects every coordinate and sparse direct dependencies among coordinates, and studies masked regression of each coordinate from the others (Section 4.1, Figure 4).
- Proves that masked regression recovers the two-stage latent-variable regression subspace up to an error that depends on off-diagonal covariance among coordinates (Proposition 1), and bounds the effect of latent variables on conditional mutual information by the conditional entropy of the latent variable (Proposition 3).
- Proves that the gap between the model's conditional mutual information estimator and the data's is bounded by the KL divergence, which is the masked language modelling loss up to a constant (Proposition 4).
- Reports unsupervised parsing on Penn Treebank WSJ10 using conditional mutual information extracted from BERT, reaching 58.74 UUAS versus 55.91 for the Klein and Manning baseline and 33.94 for PMI (Section 5.2, Table 1).

## Limits

- The theoretical analysis is in a Gaussian linear graphical model and treats masked regression rather than finite-capacity neural masked language models.
- The empirical mask comparisons use second-stage pre-training from BERT-base-uncased on three classification tasks, and the parsing evaluation uses BERT-base-cased on short WSJ10 sentences.
