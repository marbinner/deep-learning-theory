---
type: paper
title: "Toward Causal Representation Learning"
authors: [Bernhard Schölkopf, Francesco Locatello, Stefan Bauer, Nan Rosemary Ke, Nal Kalchbrenner, Anirudh Goyal, Yoshua Bengio]
year: 2021
venue: "Proceedings of the IEEE 109(5):612–634"
doi: 10.1109/JPROC.2021.3058954
arxiv: "2102.11107"
summary: A survey and position paper on causal representation learning that relates causal inference to machine learning and identifies the discovery of high-level causal variables from low-level observations as a central open problem.
review: draft
---

## What it shows

- The paper argues that causal representation learning is the discovery of high-level causal variables from low-level observations, and reviews structural causal models, interventions, and the difference between statistical and causal models (Sections II–III).
- It presents the Independent Causal Mechanisms principle and states the Sparse Mechanism Shift hypothesis as a consequence of it, and reviews how invariance and changes across environments can be used to learn causal relations (Sections IV–V).
- It discusses the learning of disentangled representations as the special case in which the causal graph among the high-level variables has no edges, notes that recovering exogenous noise variables from i.i.d. observations is ill-defined, and argues that additional assumptions, biases or supervision can select a solution (Section VI).
- It surveys implications of causality for semi-supervised learning, adversarial vulnerability, robustness, pre-training, data augmentation, self-supervision, reinforcement learning, scientific applications, multi-task learning and continual learning (Section VII).

## Limits

The paper is a review and a program for research, not a report of new identifiability theorems or experiments. Its claims about what may help machine learning are arguments and hypotheses stated by its authors, and the paper says that conditions under which causal variables can be recovered remain an open problem (Section VIII).

## Relations

The paper frames the topic of [[Causal representation learning]] and introduces its vocabulary. It cites the impossibility result of [[locatello2019challenging]] when it says that recovering the exogenous noise variables from i.i.d. observations is ill-defined, and mentions multiple views among contexts that can help identify causal structure.
