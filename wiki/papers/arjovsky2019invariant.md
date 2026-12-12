---
type: paper
title: "Invariant Risk Minimization"
authors: [Martin Arjovsky, Léon Bottou, Ishaan Gulrajani, David Lopez-Paz]
year: 2019
arxiv: "1907.02893"
summary: Introduces Invariant Risk Minimization (IRM), which learns a representation on which the optimal classifier is the same across training environments, and validates it on a synthetic task with a spurious color correlation.
review: draft
---

## What it shows

- IRM (Section 3): a learning paradigm that estimates invariant correlations across multiple training distributions, by learning a data representation such that the optimal classifier on top of it matches for all training environments.
- On the [[Colored MNIST]] synthetic task (Section 5.2): an ERM-trained model reaches below-chance accuracy in the test environment, where the color–label correlation is reversed, while an IRM-trained model relies less on color and generalizes better.

## Limits

- The Colored MNIST experiment is a synthetic task (Section 5.2), derived from MNIST, with two training environments and one test environment.