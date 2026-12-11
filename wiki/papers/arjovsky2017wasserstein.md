---
type: paper
title: "Wasserstein GAN"
authors: [Martin Arjovsky, Soumith Chintala, Léon Bottou]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning, PMLR 70:214-223"
arxiv: "1701.07875"
summary: Trains a generator by minimizing the Wasserstein-1 distance, which is continuous and differentiable almost everywhere in the generator's parameters where the Jensen–Shannon divergence is not.
review: draft
---

## What it shows

- For a fixed data distribution on a compact metric space, the Wasserstein-1 distance to the generator's distribution is continuous in the generator's parameters if the generator is continuous in them, and differentiable almost everywhere if it is locally Lipschitz with a finite expected local Lipschitz constant (Theorem 1).
- The same statements are false for the Jensen–Shannon divergence and the Kullback–Leibler divergences (Theorem 1, item 3), as a family of distributions on a line shows: it converges in Wasserstein distance and not in the others (Example 1).
- The Wasserstein distance is the supremum of an expectation difference over 1-Lipschitz functions (the Kantorovich–Rubinstein dual, Eq. (2)), which gives a training objective for a critic $f_w$ in place of the discriminator (Eq. (3)).
- With an optimal critic, the gradient of the Wasserstein distance with respect to the generator's parameters is the negative expectation of the gradient of the critic through the generator (Theorem 3).

## Limits

- The differentiability statement is an almost-everywhere statement about the distance as a function of the parameters. It does not say that the critic found by finite training attains the supremum, and the paper names the attainment of the supremum a strong assumption akin to consistency of an estimator (Section 3).
- The experiments train a critic with weight clipping to keep it Lipschitz; the theory is stated for a family of $K$-Lipschitz functions, and the paper does not prove that clipping reaches the optimal critic.
- The empirical results are on image generation at small scale by the standards of later work, and the paper reports that the method is stable on those runs; it does not prove that a global optimum is reached.
