---
type: paper
title: "Why do classifier accuracies show linear trends under distribution shift?"
authors: [Horia Mania, Suvrit Sra]
year: 2021
venue: arXiv preprint
arxiv: "2012.15483"
summary: "Gives a sufficient condition for the linear trend between in- and out-of-distribution accuracy: ordered models under a close pair of distributions have accuracies near a line, a condition measured on ImageNet and ImageNetV2."
review: draft
---

## What it shows

- Explains the linear trend under two conditions: a **model dominance** assumption — for any pair of models the less accurate one, the probability that the more accurate one is wrong while the less accurate is right is at most $\zeta$ — together with a notion of **closeness** of the two distributions measured on the correctness events of triples of models. Under both, Proposition 1 bounds the residual of any model from the line through any two others, and Corollary 1 bounds the residual of every model from one line.
- Measures the condition on real models: on the 66 ImageNet models of Recht et al. the dominance probabilities are below $0.09$ and $76\%$ are below $0.05$, and an empirical evaluation suggests that ImageNet and ImageNetV2 are $(0.31, 0.38, 0.005, 0.008)$-close; on the 30 CIFAR-10 models the dominance probabilities are below $0.08$, most at most $0.04$, and the evaluation suggests CIFAR-10 and CIFAR-10.1 satisfy the closeness with $\delta_1 = 0.0$, $\delta_2 = 1.7$, $\nu_1 = 0.005$, $\nu_2 = 0.02$, a large $\delta_2$ that gives a poor guarantee when plugged into the bound.
- Shows that neither condition alone suffices: Example 1 has ordered models that are not collinear when the distributions are unconstrained, and Example 2 has models that are far from collinear under a $(0.31, 0.38, 0.005, 0.008)$-close shift when they are not ordered.
- Notes that a new model can leave the line by being dissimilar to the previous ones, and guesses that CLIP's dissimilarity is why it is the only ImageNetV2 model with improved robustness.

> [!notation]
> - $\zeta$ — the dominance level: the largest probability, over pairs of models of the set, that the less accurate one is correct while the more accurate one is wrong.
> - $\delta_1, \delta_2, \nu_1, \nu_2$ — the parameters of the closeness of two distributions in Definition 1: $\delta_1, \delta_2$ the relative deviations and $\nu_1, \nu_2$ the absolute ones, on the correctness events of triples of models.
> - $\delta$ — the relative deviations $\delta_1, \delta_2$ of that closeness.
> - $\nu$ — the absolute deviations $\nu_1, \nu_2$ of that closeness.

## Limits

- The result is a sufficient condition, not a proof that empirical risk minimizers satisfy the correlation property: it says when a *given set* of models lies near a line, under a model-dominance assumption that the paper measures but does not prove, and a closeness of the two distributions that is itself measured empirically.
- The bound is on the residual of the accuracy pairs from a line, in the raw accuracy domain; the paper discusses probit scaling separately and does not prove the probit trend.
- The paper leaves open whether there are practical situations in which models are collinear and its conditions are violated, and why models are similar at all.