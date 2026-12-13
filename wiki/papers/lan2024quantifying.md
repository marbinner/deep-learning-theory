---
type: paper
title: "Quantifying Feature Space Universality Across Large Language Models via Sparse Autoencoders"
authors: [Michael Lan, Philip Torr, Austin Meek, Ashkan Khakzar, David Krueger, Fazl Barez]
year: 2024
venue: "arXiv preprint"
arxiv: "2410.06981"
summary: Pairs sparse-autoencoder features across language models of one family by activation correlation and finds the paired feature spaces similar under rotation-invariant indexes, most of all in middle layers.
review: draft
---

## What it shows

- Introduces a variation of the universality hypothesis it calls Analogous Feature Universality: even if sparse autoencoders across different models learn different feature representations, the spaces spanned by their features are similar, in that one space can be transformed into another by a rotation-invariant transformation (Section 1).
- Bases its definition of analogous features on Claim 3 of Olah et al. 2020, and relates its hypothesis to the weak and strong universality of Chughtai et al. 2023 (Section 2 and Appendix H).
- Pairs features of two sparse autoencoders by highest activation correlation, filters pairings that activate on non-concept tokens and many-to-one pairings, and compares the paired decoder weight matrices with SVCCA and with representational similarity analysis, against null distributions of random pairings (Section 3).
- Reports that for almost all pairs of layers after layer 0, across Pythia-70m and Pythia-160m and across Gemma-1-2B and Gemma-2-2B, the SVCCA p-values of the paired feature spaces are between 0 and 0.01 and the RSA p-values are also low but much lower, with middle layers the most similar; the Gemma-2-2B and Gemma-2-9B pair reports scores without a p-value range (Section 4.2, Figures 2 to 4).
- Reports that semantically matched subspaces — time, calendar, emotions, countries and the others of Table 1 — have paired SVCCA scores well above the mean of shuffled pairings, with p-values below 0.05 in Table 1; in Table 2 the countries group has p-value 0.07 and does not pass Test 1 (Section 4.3, Tables 1 and 2).
- Reports that SAEs trained with different seeds on the same model reach an average same-layer similarity of only 0.376, and that SAEs on randomized weights show little similarity to those on trained ones (Appendices D and E).
- Reads its results as evidence for weakly universal features — analogous feature spaces — together with a notable fraction of features idiosyncratic to particular sparse autoencoders (Section 6).

## Limits

The models compared share a tokenizer; the paper pairs features by activation correlation and so cannot compare models with different tokenizers (Limitations). The sparse autoencoders are pretrained ones of similar width, and the paper finds that the quality and the training data of an autoencoder change which features it captures: two autoencoders trained with different seeds on one model agree on average only at 0.376 for the same layer, so the measurement is of what the autoencoders captured, not of the models alone (Appendix E). The activation samples are small, 10 to 30 thousand tokens — 30 thousand for Pythia, 22.5 thousand for Gemma, 10 thousand for the Llama pair on a dataset the paper does not name — and the paper notes that a feature subspace dissimilar to another may be one that its sparse autoencoder failed to capture, so dissimilarity is not evidence that the models share no feature there (Sections 4.1, 4.2 and 6, Limitations).
