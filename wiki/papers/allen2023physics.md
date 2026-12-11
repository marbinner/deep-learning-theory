---
type: paper
title: "Physics of Language Models: Part 3.2, Knowledge Manipulation"
authors: [Zeyuan Allen-Zhu, Yuanzhi Li]
year: 2023
venue: "arXiv preprint"
arxiv: "2309.14402"
summary: Trains transformers from scratch on synthetic biographies with facts in one order, finds inverse search stays near chance at every size, and fixes it only by writing the knowledge in reverse order.
aliases: ["Allen-Zhu & Li 2023"]
review: draft
---

## What it shows

- Trains GPT-2, Llama and Mistral architectures from scratch on synthetic biographies (`bioS`, 100k documents built from six attributes with the name always the first token of each document), and tests them on knowledge tasks in both orders, forward and inverse: the main body uses 12-layer 768-dim GPT-2, and the appendix shows the same results for 2x and 5.5x larger variants, downsized from the commercial Llama and Mistral (Section 5).
- Reports that inverse search — predicting the name from the attributes, the reverse of how the facts were written — stays near chance for all model families and sizes, and that adding augmentation to training does not fix it: the models know the facts forward and not backward (Result 7, Section 5).
- Shows that when the same synthetic corpus is written with the attributes in reverse order, the previously inverse task becomes forward and its accuracy is high (paragraph before Result 8, Section 5): the model learns what it is trained on, in the order it is trained on, and the curse disappears when the data is written in both directions of interest.
- States the same phenomenon in the abstract and conclusion: when training data is "A → B", the model cannot do "B ← A" even after seeing every fact many times, and this "inverse search" failure is what the paper calls a knowledge bottleneck of language-model training (Sections 1 and 7).

## Limits

The evidence is on synthetic biographies with a controlled corpus, so what the model sees in pretraining is known exactly; the paper does not test real pretraining corpora. The models are trained from scratch at sizes up to 5.5x a small GPT-2, and the finding is about training, not about what a pretrained model could do with more data or different objectives.