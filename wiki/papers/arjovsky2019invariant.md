---
type: paper
title: "Invariant Risk Minimization"
authors: [Martin Arjovsky, Léon Bottou, Ishaan Gulrajani, David Lopez-Paz]
year: 2019
venue: arXiv preprint
arxiv: "1907.02893"
summary: Proposes Invariant Risk Minimization, finds a representation on which one classifier is optimal in every training environment, and proves it recovers the invariant predictor in a linear setting.
review: draft
---

## What it shows

- Defines an invariant predictor: a representation on which one classifier is simultaneously optimal in every environment of a set (Definition 3).
- Shows that robust learning, minimizing the maximum environment risk minus a baseline, is at a first-order stationary point of a weighted average of the environment risks, and so does not discover the invariance of its running example (Proposition 2).
- Proves that a vector is simultaneously a minimizer of convex differentiable risks of all environments through a representation if and only if it is orthogonal to every environment's risk gradient (Theorem 4), which justifies the scalar "dummy" classifier of the practical objective.
- Proves that in the linear setting of a latent linear target with independent noise, if the training environments lie in linear general position of degree $r$, a rank-$r$ representation satisfies the normal equations of every training environment if and only if it elicits the invariant predictor of every environment (Theorem 9, with Assumption 8); the set of environment second moments that fail the general position condition has measure zero (Theorem 10).

> [!notation]
> - $r$ — the degree of the linear general position, a natural number.
- Reports experiments on a linear synthetic model and on Colored MNIST, where empirical risk minimization trained on two environments whose colour-label flip probabilities are $0.2$ and $0.1$ reaches $17.1\%$ test accuracy when the test flip probability is $0.9$, and the IRM objective reaches $66.9\%$ (Table 1).

## Limits

- The theory is linear: Theorem 9 assumes a linear latent target and linear representations, and the source leaves the nonlinear case to future work (Section 4.2), since a "nonlinear general position" could not be phrased.
- The number of training environments Theorem 9 needs grows linearly with the input dimension; the source calls this pessimistic and observes that two environments often suffice in its experiments (Section 4.2).
- The experiments are a linear synthetic model and a synthetic binary classification task built on MNIST, with multilayer perceptrons; they measure accuracy on one reversed-correlation test environment, and the IRM objective has a regularizer $\lambda$ chosen by cross-validation on a held-out environment.
- [[kamath2021invariant]] show that the practical scalar form of the objective can pick a predictor that is not invariant and does worse out of distribution than empirical risk minimization, and that even the exact invariant-predictor selection can prefer a predictor with a worse worst-case risk.
