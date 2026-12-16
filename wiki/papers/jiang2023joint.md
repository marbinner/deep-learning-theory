---
type: paper
title: "On the Joint Interaction of Models, Data, and Features"
authors: [Yiding Jiang, Christina Baek, J. Zico Kolter]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2306.04793"
summary: A feature-learning framework in which expected accuracy and expected agreement have closed forms; it reproduces the Generalization Disagreement Equality without calibration, and predicts and produces partitions of CIFAR-10 that break it.
review: draft
---

## What it shows

- **A framework with closed forms** (Section 5, Propositions 5.1 and 5.2): a conceptual model of feature learning in which an image carries features that are either dominant or rare, and a model learns a sample of the features; from it the expected accuracy of one model (Proposition 5.1) and the expected agreement of an independent pair (Proposition 5.2) are derived in closed form through combinatorics.
- **GDE without calibration** (Section 1, Section 5.2, Figure 4): in the framework, agreement tracks accuracy when the counts of rare features seen by the data and by the models grow proportionally to the counts of dominant features, which the authors connect to the long-tailed distribution of features in natural data; changing the count of rare features alone breaks the equality, and coupling it with the dominant-feature counts recovers it. The framework thus explains the phenomenon as a distributional property of features, without assuming the ensemble is calibrated.
- **Predictions that hold and one that fails** (Section 6, Table 1): merging the classes of CIFAR-10 into 2, 3 or 5 superclasses changes accuracy and agreement but not their difference, as the framework predicts; partitioning CIFAR-10 images into five groups by blue intensity, each still i.i.d., makes the difference vary strongly across groups, largest at $0.10$ on the middle group and smallest at $0.05$ on the two bluest. Since each group is i.i.d., the violation implies the ensemble is not calibrated on that partition, which the authors believe to be the first direct, non-adversarial construction of natural data on which a deep ensemble is not well calibrated in distribution.

## Limits

- The framework is conceptual: its propositions are about the model it defines, with six free parameters (the probabilities that a feature is dominant or rare, the capacity of the model, the total numbers of dominant and rare features, the numbers a data point carries of each, and the agreement function), and the agreement function is chosen by the authors; the closed forms are not derived from properties of real networks, and the paper shows the framework's behaviour by numerical simulation of its own formulas (Section 5.2).
- The two experiments of Section 6 are on CIFAR-10 alone, each with 6 random seeds; the observation stage of Section 4 also uses SVHN, with models trained on random subsets of its training set; the blue-intensity partition is one particular intervention on one dataset.
- The paper states its own limitations in Appendix C.4. The paper was published as an ICLR 2024 oral, and this note quotes the arXiv preprint of `2306.04793`, which carries no venue of its own.