---
type: paper
title: "Pretraining task diversity and the emergence of non-Bayesian in-context learning for regression"
authors: [Allan Raventós, Mansheej Paul, Feng Chen, Surya Ganguli]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2306.15063"
summary: Shows a task-diversity threshold in the pretraining data of a transformer learning linear regression in context, below which it matches the Bayes estimator for pretraining tasks and above which it approaches ridge regression on new tasks.
review: draft
---

## What it shows

- Pretrains decoder-only transformers on sequences of noisy linear regression examples whose latent regression vector is drawn uniformly from a finite set of tasks, with isotropic Gaussian inputs, and evaluates on tasks seen during pretraining and on new tasks drawn from a Gaussian over all regression vectors (Section 2).
- Compares the trained transformer with the discrete minimum-mean-squared-error estimator optimal for the finite pretraining task distribution and with ridge regression with ridge parameter equal to the noise variance, optimal for the Gaussian distribution over all tasks (Section 2, Eq. (2) and Eq. (3)).
- At low task diversity, with up to about 64 tasks in the base model, the transformer tracks the discrete estimator on pretraining tasks and underperforms ridge on new tasks; above about 64 tasks it departs from the discrete estimator and approaches ridge on both distributions, with a sharper task-diversity threshold between 16384 and 32768 tasks as sequences per task grow (Section 3.1, Figures 2 and 3).
- Reports that the threshold increases with task dimension over dimensions 8, 16 and 32 (Section 3.2), and that weight decay lowers the threshold while increasing depth or embedding size raises it for the small model (Section 3.3).

## Limits

- The analysis is for linear regression with isotropic Gaussian inputs and Gaussian label noise; the paper leaves how the finding carries over to language tasks open (Section 5).
- The experiments are with finite training runs and specific transformer sizes; the paper describes the sharpness of the threshold as an extrapolation from experiments with more sequences per task (Section 3.1).
- The task diversity `M` is a property of the synthetic pretraining distribution; the paper notes it is unclear how to measure task diversity in natural corpora (Section 5).
