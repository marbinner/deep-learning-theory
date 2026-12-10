---
type: paper
title: "Statistical Queries and Statistical Algorithms: Foundations and Applications"
authors: [Lev Reyzin]
year: 2020
venue: arXiv preprint
arxiv: "2004.00557"
summary: A survey of the statistical query model, its main definitions, the lower bounds proved with statistical query dimension, and its applications to optimization, evolvability and differential privacy.
review: draft
---

## What it shows

- Defines the statistical query model of Kearns: a learner asks an oracle for estimates of the expectation of a query function, within a tolerance, instead of seeing examples (Section 2).
- Collects the main lower-bound technique, the statistical query dimension of Blum, Furst, Jackson, Kearns, Mansour and Rudich, and the bound it gives on the number of queries (Section 3.1).
- Shows that parity functions have statistical query dimension $2^n$ and are therefore not efficiently learnable with statistical queries, while they are PAC-learnable by Gaussian elimination (Section 3.1.2).
- Surveys the algorithms that are known to have an analogue that uses only statistical queries, among them gradient descent, and the few that do not (Section 3.3).
- Surveys the applications of the model to optimization and search over distributions, to evolvability and to differential privacy and adaptive data analysis (Section 4).

## Limits

- The survey states the results of other papers and attributes each to its authors; it does not prove the main lower bound itself, and presents a weaker proof for correlational queries (Section 3.1.1).
- It says that stochastic gradient descent is technically not a statistical algorithm, and that a noisy variant of it can be implemented with a statistical query oracle (Section 3.3, footnote 3).
- Its treatment of the applications is uneven: the equivalence with evolvability and with local differential privacy is stated without proof details (Sections 4.2 and 4.3), while the planted clique lower bound is worked through (Section 4.1.2).
- It is a survey of the statistical query model for concept classes over a distribution; it does not derive lower bounds for the function class of a trained deep network.