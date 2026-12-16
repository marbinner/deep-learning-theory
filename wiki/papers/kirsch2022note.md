---
type: paper
title: "A Note on 'Assessing Generalization of SGD via Disagreement'"
authors: [Andreas Kirsch, Yarin Gal]
year: 2022
venue: "Transactions on Machine Learning Research (TMLR)"
arxiv: "2202.01851"
summary: "Reproduction and critique of the Generalization Disagreement Equality: the calibration that implies it deteriorates as disagreement grows, so the bound is circular, and simplified probabilistic proofs of the theorems."
review: draft
---

## What it shows

- **Simplified proofs** (Section 3, Section 4): the theorems of Jiang et al. (2022) rephrased with a parameter distribution and transformed random variables instead of a hypothesis space of one-hot outputs. The paper restates GDE (Definition 3.2), class-wise calibration (Definition 3.3) and class-aggregated calibration, proves that class-wise calibration implies GDE (Theorem 4.4) and that the CACE bounds the gap between expected test error and expected disagreement (Theorem 4.5), each in a few lines, and shows CACE is at most $2$ (Conclusion 3), narrowing the range $[0, K]$ of Jiang et al.
- **The calibration explanation is circular in practice** (Section 1, Section 5, Figure 1): on an ensemble of 25 WideResNet-28-10 models trained on CIFAR-10, every calibration metric the note examines — ECE, CACE and class-wise calibration error — deteriorates as the predicted error (the disagreement rate) increases, both in distribution on CIFAR-10 and under the shift to CINIC-10, and worsens further under the shift; the same holds on ImageNet and PACS (Appendix E.2). Since calibration must be measured on the distribution being evaluated, bounding the test error by CACE reintroduces the need for labels. Meanwhile the GDE gap itself stays flat and the test error grows almost linearly with the disagreement, so the empirical regularity is not explained by the calibration metrics: "they are not explained by the proposed calibration metrics".
- **Deep ensembles need not be forced into one-hot outputs** (Section 5): the regular deep ensemble, which averages softmax probabilities, is better calibrated than the same ensemble made to satisfy the Top1-Output-Property of Jiang et al., yet the GDE gap behaves the same way; the note hypothesizes that each member's own predictive distribution is better calibrated than its one-hot output.

## Limits

- The reproduction's empirical part is one ensemble of 25 WideResNet-28-10 on CIFAR-10 with two evaluation sets, plus ImageNet and PACS in its appendix; its claim is about those measurements, and it takes no position on architectures it did not run.
- The note's theorems are equivalent restatements, not new results; its critique is that the sufficient condition (calibration on the evaluated distribution) cannot be checked without labels and does not hold where it is needed.
- The review record: the paper was reviewed on OpenReview (TMLR); the arXiv record of `2202.01851` carries the title above and acknowledges the TMLR reviewers in its text.