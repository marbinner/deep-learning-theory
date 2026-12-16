---
type: paper
title: "Data Distributional Properties Drive Emergent In-Context Learning in Transformers"
authors: [Stephanie C. Y. Chan, Adam Santoro, Andrew K. Lampinen, Jane X. Wang, Aaditya K. Singh, Pierre H. Richemond, James L. McClelland, Felix Hill]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022), 18878–18891"
arxiv: "2205.05055"
doi: 10.52202/068431-1371
summary: In-context learning emerges in a transformer on Omniglot image-label sequences only when the data is bursty and has a large number of rarely occurring classes; the modes trade off unless the class distribution is skewed.
review: draft
---

## What it shows

- Trains a 12-layer transformer (embedding size 64) on sequences of Omniglot image-label pairs in which the label of each class is fixed across training, and evaluates in-context learning on 4-shot 2-way sequences whose classes were never seen in training and whose labels are re-assigned per sequence, and in-weights learning on trained classes whose query is absent from the context.
- In-context learning emerges when the training data is **bursty** (the query class appears three times in the context of a bursty sequence) and has **a large number of rarely occurring classes**: increasing the number of classes from 100 to 1600, and further to 12800 by rotating and flipping the images, improves in-context learning; both properties are needed together (Section 3.1, Figures 2 and 3).
- Two further interventions that make item meanings dynamic — **label multiplicity** (several labels per class) and **within-class variation** (pixel noise, or the full 20-exemplar Omniglot classes) — also bias the model towards in-context learning (Section 3.1, Figures 4 and 5).
- Under a uniform marginal over classes, in-context learning and in-weights learning **trade off**: greater burstiness or more classes raise one and lower the other, and models that start with an in-context bias can drift to in-weights learning over training (Sections 3.1 and 4). Training on a **skewed Zipfian marginal** over classes lets both co-exist: at Zipf exponent $1$ the model keeps high in-context learning and high in-weights learning of the ten most common classes, while rare classes are never memorized (Section 3.2, Figure 6).
- **Architecture matters too.** Vanilla RNNs and LSTMs matched to the transformer in depth, hidden size and number of parameters, trained on the same data, never rise above chance on in-context evaluation, while the transformer also does better at in-weights learning (Section 3.3, Figures 7 and 8; Appendix C).

## Limits

- The experiments are on Omniglot image sequences with a small transformer (831,479 parameters at 12 layers) and integer labels; the paper does not test language models. The link to in-context learning in language models is an interpretation the paper offers, not a result it shows.
- In-context learning is evaluated on previously seen labels (0 and 1) on novel image classes, not on novel labels; the paper notes that this makes the evaluation harder for the model, not easier (Appendix B).
- The Zipf-exponent sweet spot is regime-specific: the paper says the exponent at which both modes co-exist may differ in another training regime (Section 3.2).
- The trade-off is characterized as a "bias": because the labels are fixed across training, an in-context strategy and an in-weights strategy give the same answer on the training data, and the evaluation sequences are ambiguous by design (Section 4).