---
type: paper
title: "How Optimality Structures Sparse Dictionaries: Theory for Interpreting SAE Representations"
authors: [William Dorrell]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.02385"
summary: Derives necessary first-order conditions for optimal sparse dictionaries and uses them to explain hierarchical feature splitting, absorption, residuals, dense antipodal features and the wide-dictionary ray-clustering limit.
review: draft
---

## What it shows

- Studies the nonnegative $\ell_1$-penalized dictionary learning problem with unit-norm columns and a bias, and derives necessary first-order conditions on the relationships between features (Section 4, equation (6)) and between features and the reconstruction residual (Section 5, equations (7) and (8)).
- Shows that a feature is stable only if a vector of cosine similarities to the other atoms lies in the convex hull of the normalized codes observed while that feature is off; hierarchically related features whose joint distribution has no range variation violate this condition, and feature splitting or absorption restores stability by making the learned features mutually exclusive (Section 4).
- Derives a residual condition for a feature left in the residual, and uses it to argue that a hierarchical sub-feature is forced into its parent's atom (Section 5).
- Studies the wide-dictionary limit, where the problem is convex in the code similarity matrix, and shows that an optimal solution can use one neuron per datapoint and that the narrowest globally minimal dictionary is determined by the number of rays from the optimal bias needed to hit every datapoint farther than $\lambda$ from it, with a second-order condition testing whether an additional neuron can lower the loss (Section 7 and Appendix F).
- Tests the pairwise feature condition on vanilla sparse autoencoders trained on layer 8 of GPT-2 small on OpenWebText, finding no violations in-distribution and increasing violations when the trained autoencoder is applied to other layers or other datasets (Section 4).

## Limits

The conditions are necessary rather than sufficient, are derived for vanilla dictionary learning rather than any particular encoder, and are tested only on pairs and small subsets of features. The paper presents the theory as describing constraints imposed by dictionary learning optimality, not as an identification of the features a neural network actually uses. It does not derive a statistical predictor of whether a wider dictionary splits a feature or recovers a missing one for arbitrary data distributions.
