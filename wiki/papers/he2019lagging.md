---
type: paper
title: "Lagging Inference Networks and Posterior Collapse in Variational Autoencoders"
authors: [Junxian He, Daniel Spokoyny, Graham Neubig, Taylor Berg-Kirkpatrick]
year: 2019
venue: "ICLR 2019"
arxiv: "1901.05534"
summary: "Studies posterior collapse through training dynamics, finds a lagging inference network drives the model to ignore the latent, and avoids collapse by aggressively optimizing the inference network."
review: draft
---

## What it shows

- Posterior collapse is a local optimum of the ELBO in which the approximate and model posteriors both equal the prior; the source separates model collapse, where the model posterior equals the prior, from inference collapse, where the approximate posterior does (Section 2.2).
- On a synthetic sequence dataset, a basic VAE with an LSTM encoder and decoder has an approximate posterior that lags behind the moving model posterior in early training and converges to the collapsed optimum; aggressively optimizing the inference network moves the approximate posterior toward the model posterior and avoids collapse (Sections 3 and 4, Figures 1 and 2).
- The proposed training procedure optimizes the standard ELBO without new model components: it alternates inference-network updates and generator updates, with the aggressive phase stopped when the validation mutual information stops climbing (Section 4.2, Algorithm 1). In the implementation, the inner loop stops when the ELBO objective stays the same or decreases across 10 iterations, and a separate analysis fixes a budget of inner-loop updates (Section 6.5).
- On text (Yahoo, Yelp) and image (OMNIGLOT) density estimation with LSTM and gated PixelCNN decoders, the method avoids posterior collapse without annealing and attains comparable or better held-out negative log likelihood than autoregressive and VAE baselines, with five random restarts (Section 6, Tables 1 and 2).

## Limits

The evidence is empirical on a synthetic sequence task and three benchmarks, not a theorem about general nonlinear VAEs. The method is slower than basic VAE training (the source reports about two to three times slower than VAE, depending on the dataset), and the source's analysis of lagging inference is based on tracking posterior means, not on a proved law of training dynamics (Sections 3, 6.3 and 7). The experiments use the source's own architectures and training protocols.
