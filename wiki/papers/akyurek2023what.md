---
type: paper
title: "What learning algorithm is in-context learning? Investigations with linear models"
authors: [Ekin Akyürek, Dale Schuurmans, Jacob Andreas, Tengyu Ma, Denny Zhou]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2211.15661"
summary: Proves that transformers can implement gradient descent and ridge regression on linear regression, and finds that trained in-context learners match these algorithms and change between them with depth and noise.
review: draft
---

## What it shows

- Proves by construction that a transformer with a constant number of layers and $O(d)$ hidden units can compute one step of gradient descent on a ridge-regularized linear regression objective, and that one with $O(d^2)$ hidden units can compute a Sherman–Morrison update of the closed-form ridge solution.
- Trains a 16-layer transformer on linear regression prompts with 40 examples and measures two distances between the learner and standard algorithms: the squared difference of predictions and the difference of the linear weights implied by the predictions.
- On noiseless data the learner agrees closely with ordinary least squares, and therefore with the minimum-norm solution when the problem is underdetermined. On noisy data the ridge penalty that best explains the learner is the one that minimizes Bayes risk, the ratio of the noise variance to the prior variance, for every noise level and prior variance tested.
- Varies depth and hidden size. One-layer models are best matched by a single gradient step, two- to four-layer models by ridge regression, and models with at least eight layers by ordinary least squares; similar changes appear with hidden size.
- Probes the hidden states and finds that the moment vector $X^\top y$ becomes decodable around layer 7 and the least-squares weight vector around layer 12, both nonlinearly.

## Limits

The constructions are upper bounds on what a transformer can compute, not descriptions of what training finds. The behavioural experiments are on linear regression in 8 dimensions for the depth study and 16 dimensions for the hidden-size study, with at most 16 layers; the probing experiment is on 4 dimensions. The paper studies only linear regression and does not test its account on language models.
