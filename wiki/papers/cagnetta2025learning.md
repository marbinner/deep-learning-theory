---
type: paper
title: "Learning curves theory for hierarchically compositional data with power-law distributed features"
authors: ["Francesco Cagnetta", "Hyunmo Kang", "Matthieu Wyart"]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (PMLR 267)"
arxiv: "2505.07067"
summary: "Models hierarchical classification and next-token prediction with Zipf-distributed production rules, deriving learning curves and testing them on deep CNNs and transformers."
review: draft
---

## What it shows

- Defines a random hierarchy model whose production rules follow a Zipf law in one layer of the hierarchy while being uniform in the others (Section 2).
- Derives, under Assumption 3.1, the sample size needed to resolve the correlation of each production rule in root classification as proportional to its inverse probability, and from it a test error that counts the probability of the resolved rules and decays as a power law with exponent a/(1+a) (Section 4.1, Eqs. (7) and (8)).
- Reports that deep convolutional networks trained on root classification of the model follow those predictions: the curves agree with Eqs. (7) and (8), and the preasymptotic phase is controlled by the hierarchical structure while the Zipf distribution determines the asymptotic decay (Section 4.3, Figures 2 and 3).
- Derives, under Assumption 3.1, the sample complexity of a production rule of rank r at level l in next-token prediction, proportional to the inverse of its probability and of the inverse participation ratio of the rule distribution (Section 5.1, Eqs. (13) and (14)).
- Predicts that for next-token prediction the Zipf distribution changes the residual cross-entropy but not the asymptotic scaling exponent, which depends only on the hierarchical structure (Sections 5.1 and 6), and reports that depth-four transformers follow this prediction (Section 5.2, Figure 6).
- Concludes that, in both tasks, production rules leading to rare features require more data and cannot be deduced from more frequent rules (Section 6).

## Limits

- The derivations of the learning curves rest on Assumption 3.1, that each production rule is learned when its effect on correlations is detectable, which the paper states as an assumption rather than deriving from the training dynamics (Section 3.2).
- The analytic treatment has a Zipf distribution in one layer only; the footnote to Section 2 says that Zipf rules in all layers would change the feature distribution but conjectures that the main conclusions still hold, and Section 4.2 only sketches the extension to a nonuniform layer other than the bottom one.
- The derivation of the classification test error assumes that all input patches must be resolved; the paper notes that depending on the ratio of the number of rules per symbol to the maximum unambiguous number, the root may still be inferred without resolving every patch, whereas when each symbol uses the maximum number as in Figures 2 and 3, changing one patch changes the root label with high probability, and points to an optimal-decoder result for that case (Section 4.1, footnote 2).
- The empirical results are measurements on deep convolutional networks (Figures 2, 3, 7 and 8) and on transformers, both one-layer (Figure 4) and depth-four (Figure 6), at the sizes given in the figure captions and Appendix C, with network and training parameters in Appendix A; they do not prove that rare rules cannot be deduced from frequent ones in other architectures, distributions or data models.
- The data model is a probabilistic context-free grammar with a fixed tree topology; the paper lists varying tree topology and context-dependent effects as limitations (Section Limitations).
