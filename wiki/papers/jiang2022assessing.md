---
type: paper
title: "Assessing Generalization of SGD via Disagreement"
authors: [Yiding Jiang, Vaishnavh Nagarajan, Christina Baek, J. Zico Kolter]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2106.13799"
summary: Reports that the disagreement rate of two SGD-trained networks on unlabeled data nearly equals their test error, and proves that calibration of the ensemble implies this equality, with the calibration error bounding the gap.
review: draft
---

## What it shows

- **The observation, strengthened** (Section 1, Section 3, Figures 1 to 5): two networks of the same architecture trained on the same data with different random seeds — different initialization, data order, or disjoint halves of the data — disagree on unlabeled test data at nearly their test error. On variants of Residual Networks, convolutional networks and fully connected networks trained with momentum SGD on CIFAR-10/100 and SVHN, the points (disagreement, test error) lie near the diagonal: between $y=x$ and $y=0.9x$ for pairs that differ in data, and between $y=x$ and $y=1.3x$ for pairs that differ only in initialization or order, with correlation coefficients generally above $0.85$. The disagreement rate captures even minute variations in test error under varying hyperparameters. This extends and strengthens the "Agreement Property" of Nakkiran and Bansal (2020), which required the two runs to be on separate training sets, and it needs no fresh labels.
- **Calibration implies the equality** (Definitions 4.1 to 4.4, Theorem 4.1, Theorem B.1): if the ensemble that averages the one-hot predictions of the runs is class-wise calibrated on the test distribution, the expected disagreement equals the expected test error (Theorem 4.1); the weaker class-aggregated calibration suffices (Theorem B.1). The results hold for any stochastic learning algorithm, any hypothesis class, and any source of stochasticity, provided calibration holds on the distribution where GDE is measured.
- **The calibration error bounds the gap** (Definition 4.4, Theorem 4.2): the absolute difference between the expected disagreement and the expected test error is at most the Class Aggregated Calibration Error (CACE) of the ensemble on the distribution, an integral over confidence values of the deviation from calibration, weighted by the mass at each confidence.
- **Calibration holds approximately in practice** (Section 5, Figures 6 to 8, Tables 1 and 3): ensembles of 100 SGD-trained ResNet18s on CIFAR-10 nearly satisfy class-aggregated calibration, and the CACE across the four stochasticity settings tracks the gap between test error and disagreement: CACE for pairs differing in data is two to three times smaller than for pairs differing only in initialization or order, paralleling the gap. The bound itself is loose in practice (Table 1: gap $0.012$ against CACE $0.0437$ for AllDiff on a 10,000-example subset of CIFAR-10).
- **Calibration is not necessary** (Proposition B.1): GDE can hold for an ensemble that is not class-aggregated calibrated; the paper's example has infinitely many non-calibrated configurations with the same expected disagreement and test error.
- **Distribution shift, preliminarily** (Section 3, Figure 5): on pairs of ResNet50s trained on one domain of PACS and evaluated on the others, GDE holds approximately for most source-target pairs, with three exceptions among the ImageNet-pre-trained models.

## Limits

- The theory assumes calibration on the distribution where the equality is measured, and the paper gives no characterization of when calibration holds; verifying CACE is small needs labels on the test distribution, which defeats the purpose of a label-free estimate ([[kirsch2022note]] calls this circularity out).
- The theorems are about the expectation over the training stochasticity; the observation that a single pair is close to the expectation is empirical, and the source leaves the smallness of this variance unexplained (its Corollary B.1.1 offers only a preliminary discussion).
- The empirical scope is near-interpolating networks on CIFAR-10/100 and SVHN trained with momentum SGD, plus a preliminary PACS study; the PACS deviations show the equality is not universal under distribution shift.
- The paper's venue: an ICLR 2022 paper, a spotlight, on the conference's own programme; the arXiv record of the identifier `2106.13799` carries the same title and the same four authors as the paper's own rendering.