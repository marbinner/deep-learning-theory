---
type: paper
title: "Grokking Beyond Neural Networks: An Empirical Exploration with Model Complexity"
authors: ["Jack Miller", "Charles O'Neill", "Thang Bui"]
year: 2023
venue: Transactions on Machine Learning Research
arxiv: "2310.17247"
summary: "Finds grokking in Gaussian processes and linear regression, and proposes that it occurs when complex low-error solutions are easier to reach than the simple ones to which regularisation then leads."
review: draft
---

## What it shows

- Gaussian process classification and a linear model trained by gradient descent can grok (Section 2.1). For the linear model "a very specific set of circumstances" was needed: two training points, three misleading features and an initialization that favours them.
- Without the weight penalty the linear model does not grok in 1,000,000 epochs (Appendix K.3), and without the complexity term of the objective the Gaussian process classifiers do not grok either (Appendix L).
- In Gaussian process regression of a sine wave, of three starting points only the one with low error and high complexity leads to grokking (Section 2.3.1, Figure 5).
- In Bayesian neural networks on a parity of 3 bits with 27 uninformative ones, the error falls first and the complexity after it, and grokking occurs where the complexity falls most (Section 2.3.2, Figure 6).
- Adding uninformative input dimensions lengthens the gap between fitting and generalising on six algorithmic datasets modulo 7, with a correlation that is high on a logarithmic scale (Section 2.2, Figure 4, Appendix F).
- It proposes a mechanism in terms of error and complexity alone, not tied to neural networks (Section 3), and argues that the accounts by weight norm and by the emergence of general representations or circuits are instances of it (Appendix G).

## Limits

- The authors do not claim that the mechanism is the only route to grokking: neural networks can grok without explicit regularisation (Section 3).
- In Gaussian process classification the measured complexity does not follow grokking clearly, because the approximation and the prior are optimised together (Section 4.1 and Appendix O).
- The linear example is a constructed one, and its validation accuracy does not always reach 100% (Sections 2.1.1 and 4.1).
- The assumption that the simplest solutions generalise better is made and not tested (Section 3, Assumption 1).
