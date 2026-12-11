---
type: paper
title: "Query-Key Normalization for Transformers"
authors:
  - Alex Henry
  - Prudhvi Raj Dachapally
  - Shubham Shantaram Pawar
  - Yuxuan Chen
year: 2020
venue: "Findings of the Association for Computational Linguistics: EMNLP 2020"
arxiv: "2010.04245"
doi: 10.18653/v1/2020.findings-emnlp.379
summary: Introduces query-key normalization (QKNorm), which replaces the attention dot product with a cosine similarity of the queries and keys scaled by a learnable parameter, and reports BLEU gains on five low-resource translation pairs.
review: draft
---

## What it shows

- It defines query-key normalization, QKNorm (Section 2, Eq. 2; Section 3, Eqs. 3 to 5): $\ell_2$ normalization of each query and key row along the head dimension before their product, so that each entry of the query-key product is a cosine similarity, scaled up by a learnable scalar initialized from the 97.5th percentile sequence length of the training data, as $\log_2$ of its square minus itself (Eq. 3 of the source), in place of dividing by the square root of the embedding dimension. It complements layer normalization rather than replacing it.- It reports that QKNorm improves test BLEU on all five low-resource translation pairs it tries, by an average of 0.928 BLEU over the baseline of Nguyen and Salazar (2019), which uses scaled dot-product attention with ScaleNorm (Section 4, Tables 2 and 3; both architectures use PreNorm and FixNorm).
- It conjectures that the unnormalized dot product is unbounded and can saturate the softmax, which "limits the complexity of the patterns that attention heads can learn", and that cosine similarity keeps the inputs of softmax in a narrower range, giving more diffuse attention patterns (Section 1; Section 3; the heatmaps of Figures 1 and 2 illustrate the difference on one encoder layer).
- In ablations on IWSLT'15 English-to-Vietnamese, removing the learnable scale costs the most, about 8.7 BLEU, and $\ell_2$-normalizing the values along with the queries and keys costs 0.90 BLEU against the full model (Appendix C, Table 6). Varying the number of heads from 2 to 32 leaves the score within about 0.9 BLEU (Appendix A, Table 4).

## Limits

- The experiments are five low-resource machine-translation pairs with models of 31M to 48M parameters, plus a heatmap comparison on IWSLT'16 de→en (Section 3); whether the benefits dissipate with more training data or in high-resource settings is left to future work (Section 5).
- The bound and the saturation argument are conjectures: the paper says that cosine similarities are bounded by $[-1,1]$ but that this "creates the opposite problem as input to softmax", and that identifying exactly where QKNorm helps and why "requires further research" (Section 3; Section 5). The initialization of the learnable scale is a rule of thumb arrived at empirically (Appendix B).
