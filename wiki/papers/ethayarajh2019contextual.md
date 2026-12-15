---
type: paper
title: "How Contextual are Contextualized Word Representations? Comparing the Geometry of BERT, ELMo, and GPT-2 Embeddings"
authors: [Kawin Ethayarajh]
year: 2019
venue: "Proceedings of the 2019 Conference on Empirical Methods in Natural Language Processing and the 9th International Joint Conference on Natural Language Processing (EMNLP-IJCNLP), pp. 55-65"
arxiv: "1909.00512"
doi: 10.18653/v1/D19-1006
summary: "ELMo, BERT and GPT-2 are anisotropic in every non-input layer, more so in higher layers, and a static embedding explains under 5% of the variance of a word's representations."
review: draft
---

## What it shows

- The contextualized representations of every word are not isotropic in any non-input layer of ELMo (2 layers), BERT (base, cased, 12 layers) and GPT-2 (12 layers), pre-trained on their language modelling tasks: the average cosine similarity between uniformly randomly sampled words is non-zero, so the representations occupy a narrow cone; the anisotropy grows with layer, and in GPT-2's last layer two random words have on average an almost perfect cosine similarity (Sections 1 and 4.1, Figure 1).
- A word's self-similarity, its average cosine similarity across contexts, adjusted for anisotropy by subtracting the average cosine similarity of randomly sampled words, falls with layer in all three models: higher layers are more context-specific (Section 4.2, Definition 1).
- After adjusting for anisotropy, in no layer of any of the three models can more than 5% of the variance in a word's contextualized representations be explained by their first principal component (Section 4.3, Definition 3), so a static embedding is a poor replacement for the contextualized ones.

## Limits

- The measurements are of three pre-trained base-size models (ELMo, BERT-base cased, GPT-2) on sentences of the SemEval Semantic Textual Similarity tasks of 2012 to 2016, for words appearing in at least 5 unique contexts; the paper does not study models trained from scratch or of other sizes.
- The paper reports anisotropy and its layer profile; it does not prove that any training procedure produces it, and it leaves open whether the differences between the three models' intra-sentence similarity can be traced to their architectures (Section 4.2).
- The suggestion that an anisotropy penalty on the language modelling objective might help is future work, not a result of the paper (Section 5).

## What this note holds

The text is arXiv's rendering of 1909.00512; the venue and pages come from the record `https://doi.org/10.18653/v1/D19-1006` of the DOI, which is the ACL Anthology entry of the EMNLP-IJCNLP 2019 proceedings.