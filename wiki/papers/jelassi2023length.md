---
type: paper
title: "Length Generalization in Arithmetic Transformers"
authors: [Samy Jelassi, Stéphane d'Ascoli, Carles Domingo-Enrich, Yuhuai Wu, Yuanzhi Li, François Charton]
year: 2023
venue: "arXiv preprint arXiv:2306.15400"
arxiv: "2306.15400"
summary: Relative position embeddings let encoder-only transformers trained on five-digit addition generalize to fifteen-digit sums; absolute embeddings do not; train set priming extends length generalization to multiplication.
review: draft
---

## What it shows

- Reports that encoder-only transformers and universal transformers trained on 5-digit addition reach 99.9% accuracy on 10-digit and 98.3% on 15-digit test sums with relative position embeddings on the keys, while models with absolute position embeddings reach at most 3.1% on 6-digit sums and 0% beyond (Section 3, Table 1).
- Reports that almost all failures of the extrapolating models on 20-digit sums involve at least three carries and two consecutive carries, and that larger values of either count have no further impact (Section 6.2, Figure 6).
- Reports that a test of the carry-propagation hypothesis — training on element-wise addition, which has no carries — fails to generalize with absolute embeddings and does with relative ones, which rules out carry propagation as the reason relative encodings extrapolate (Section 6.1).
- Proposes train set priming, adding 10 to 50 long sequences to the training set, and reports that it lets models trained on 5-digit by 3-digit multiplication generalize to 35-digit by 3-digit multiplication (abstract; Section 5.2).

## Limits

The addition experiments pad the operands to fixed length and train one model per configuration; the failure analysis of Section 6.2 is over the runs of one configuration, a universal transformer at 57% accuracy on 20-digit sums. The paper does not vary the distribution of carry-chain lengths in the training data, and it does not study decimal addition beyond 20 digits. The priming results are for multiplication; the paper lists extending priming to other problems as open.