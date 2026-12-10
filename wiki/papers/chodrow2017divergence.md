---
type: paper
title: "Divergence, Entropy, Information: An Opinionated Introduction to Information Theory"
authors: [Philip S. Chodrow]
year: 2017
venue: "arXiv preprint"
arxiv: "1708.07459"
summary: "An introduction to information theory that starts from the Kullback-Leibler divergence, derives entropy and mutual information from it, and proves Gibbs' inequality, the chain rule and the data processing inequality."
review: draft
---

## What it shows

- Defines the Kullback-Leibler divergence of two distributions on a finite set, and proves Gibbs' inequality: the divergence is nonnegative, and zero only for two equal distributions (Definitions 1 and 2, Theorem 2).
- Defines the Shannon entropy and derives it from the divergence: the entropy is the logarithm of the size of the alphabet less the divergence from the uniform distribution, so that it is largest, at the logarithm of the alphabet size, exactly for the uniform distribution (Definition 3, Theorem 3 and the remark after it).
- Defines the conditional entropy and proves that it is the entropy of the pair less the entropy of the conditioning variable, and that conditioning cannot increase the entropy (Definitions 7, Theorems 5 and 6).
- Defines the mutual information as the entropy less the conditional entropy, and proves that it equals the divergence between the joint distribution and the product of the marginals, is symmetric and nonnegative, and vanishes exactly for independent variables (Definition 8, Theorem 7, Corollaries 1 and 2).
- Defines the conditional mutual information and proves the chain rule: the information a pair carries about a third variable is the information in the second variable plus the information in the first given the second (Definition 9, Theorem 9).
- Proves the data processing inequality: if one variable is a function of another, the mutual information with a third variable cannot increase (Theorem 8).

## Limits

- The notes treat discrete random variables on finite alphabets. They explain why they do not define the differential entropy of continuous variables: it can be negative and is not invariant under a change of coordinates (Section 2).
- The treatment is an introduction, not a reference: several proofs are omitted or cited, and the notes say so.
- The data processing inequality is stated for the third variable a function of the second, which the notes call a special case of the general form (Theorem 8 and the remark after its statement, before its proof).
