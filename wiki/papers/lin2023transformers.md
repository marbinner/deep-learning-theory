---
type: paper
title: "Transformers as Decision Makers: Provable In-Context Reinforcement Learning via Supervised Pretraining"
authors: [Licong Lin, Yu Bai, Song Mei]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.08566"
summary: "Analyzes supervised pretraining for in-context reinforcement learning, bounding the imitation error of the expert algorithm and constructing transformers that approximate LinUCB, Thompson sampling and UCB-VI."
review: draft
---

## What it shows

- Gives a framework for supervised pretraining for in-context reinforcement learning that includes Algorithm Distillation and Decision-Pretrained Transformers as special cases (Section 2).
- Proves, under approximate realizability of the expert algorithm's conditional expectation by the algorithm class, a bound on the Hellinger distance and on the expected cumulative reward gap between the supervised-pretrained algorithm and the reduced expert algorithm, scaling with the model class's covering number and a distribution ratio (Section 3.1, Theorem 6).
- Shows that transformers with masked ReLU attention can approximate soft LinUCB for stochastic linear bandits with log-probability error at most epsilon (Section 4.1, Theorem 8), approximate soft Thompson sampling for linear bandits under Assumptions B and C (Section 4.2, Theorem 10, stated informally; formally Theorem 23), and represent soft UCB-VI for tabular MDPs exactly (Section 4.3, Theorem 12).
- Derives regret bounds for the learned transformer algorithms in the respective settings (Theorems 9, 11 and 13).
- Reports preliminary experiments validating in-context RL in the setup (Section 5).

## Limits

- The approximation constructions require embedding maps and clipping values chosen for the construction; they show existence of transformer parameters, not that gradient training finds them.
- The statistical bound of Theorem 6 does not depend on the algorithm class being induced by transformers, and its guarantee for Algorithm Distillation inherits the quality of the source algorithm (Section 3.2).
- The transformer constructions use ReLU attention rather than softmax attention for technical reasons (Section 2, Definition 1).
