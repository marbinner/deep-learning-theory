---
type: paper
title: "Complexity Matters: Feature Learning in the Presence of Spurious Correlations"
authors: [Guanwen Qiu, Da Kuang, Surbhi Goel]
year: 2024
venue: "International Conference on Machine Learning (ICML) 2024"
arxiv: "2403.03375"
summary: Studies Boolean core and spurious features with controlled correlation and complexity, finding gradient gaps before training, concurrent learning phases, separate subnetworks and persistence.
review: draft
---

## What it shows

- Defines a Boolean spurious-feature dataset in which a core parity or threshold-staircase function on $c$ coordinates and a spurious function on $s$ coordinates are correlated with strength `\lambda` by mixing samples where they agree and disagree, with the label equal to the core feature (Section 2).
- Reports that simpler spurious features and stronger correlation slow the convergence of the core feature on a two-layer network trained online by batch SGD with cross-entropy loss (Section 3, finding R1 and Figure 3), that core and spurious features are learned by two separate subnetworks (finding R2), that spurious features persist after the core feature is learned (finding R3), and that last-layer retraining helps mainly by reducing weights on the spurious subnetwork (finding R4).
- Reports that on threshold-staircase features the learning phases of core and spurious features are not separated and both are learned concurrently, unlike the parity case with a clear spurious-then-core phase (Section 1 and Section 3, finding R5).
- Computes the population gradient gap at initialization for parity features in a one-hidden-layer ReLU network, with all-ones input weights for the informal Lemma 1 in Section 4 and with a symmetric random-sign initialization for the coordinate-wise calculation in Appendix B.1.4, showing a larger gap on a simpler spurious parity than on a more complex core parity when the correlation is strong in the informal all-ones statement (Section 4, Lemma 1, and Appendix B.1.4, Lemma 1 (formal)).
- Gives a heuristic analysis after the spurious feature reaches the Bayes-optimal predictor: the gradient on core weights is smaller by a factor $4\lambda(1-\lambda)$, and a complete-correlation assumption gives persistence of the learned spurious feature (Section 4, Lemmas 3 and 4 and Assumption 1).

## Limits

- The arXiv record (2403.03375) carries the title "Complexity Matters: Dynamics of Feature Learning in the Presence of Spurious Correlations"; the ICML 2024 proceedings print the title without "Dynamics of". This note keeps the published title, as the venue line says, and the arXiv title is quoted here so a reader can find the paper under either.
- The theoretical analysis is not an end-to-end analysis of the general spurious-parity dynamics: the paper says understanding end-to-end dynamics in the Boolean case is limited and leaves the full case analysis to future work (Section 4).
- The empirical findings are on the paper's Boolean, semi-synthetic and vision datasets with specified two-layer or multi-layer networks and training setups; the experiments do not establish a general data statistic that predicts learning order in arbitrary architectures. The paper does not state the activation function of the two-layer network of the experiments: the ReLU network appears only in the theoretical analysis of Section 4 and in the one-hidden-layer model of Appendix B.1.2.
- The paper says its dataset assumes spurious and core features are completely separate, which may not hold in real data (Section 5).

> [!notation]
> - $c$ — the number of coordinates of the core feature.
> - $s$ — the number of coordinates of the spurious feature.
