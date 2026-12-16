---
type: paper
title: "Training data influence analysis and estimation: a survey"
authors: [Zayd Hammoudeh, Daniel Lowd]
year: 2024
venue: Machine Learning 113, 2351–2403
arxiv: "2212.04612"
doi: 10.1007/s10994-023-06495-7
summary: A survey of training data influence analysis that formalizes pointwise influence and compares the seven main estimators, including influence functions, leave-one-out retraining, Shapley values and TracIn.
review: draft
---

## What it shows

- Defines pointwise training data influence as a function from a training example and a test example to a real number, and distinguishes an influence from its estimate (Section 3.1).
- Groups the modern methods into retraining-based methods, which retrain the model on subsets, and gradient-based estimators, which use the alignment of training and test gradients either at the final parameters or along the training trajectory (Section 3.1.2).
- Formalizes leave-one-out influence and its exact computation by $n$ retrainings, Shapley value influence as the weighted average of the marginal effect over all training subsets, and their computational complexity (Sections 4.1 and 4.3).
- Formalizes influence functions as the static gradient-based estimator of [[koh2017understanding]], states their assumptions (twice differentiability and strict convexity, stationarity, a positive-definite Hessian), their Hessian-vector-product implementation and their cost, and notes that the assumptions often fail for deep models (Section 5.1.1).
- Reviews the follow-on work: group influence, Arnoldi-based and tree-specific estimators, the representer point method, and the dynamic estimators TracIn and HyDRA (Sections 5.1 and 5.2).
- Reports the critique of Bae et al. that the influence function estimates a prediction-constrained leave-one-out effect, the proximal Bregman response function, rather than exact leave-one-out influence (Section 5.1.1.2).
- States that for a coherent group the magnitude of the group influence is often bounded below by the sum of the magnitudes of its pointwise influences, so summing pointwise estimates tends to underestimate the true group influence (Sections 3.2 and 5.1.1.3).

## Limits

The survey covers the methods it judges most impactful and treats pointwise influence as its primary object; group and joint influence are summarized rather than developed (Section 3.2). Its comparisons of accuracy and complexity are the authors' reading of the cited papers, and it presents no experiments of its own. It states that exact influence for a multilayer parametric model can be NP-complete in the worst case, and that the estimators trade accuracy for cost (Section 1).