---
type: paper
title: "Fixing a Broken ELBO"
authors: [Alexander A. Alemi, Ben Poole, Ian Fischer, Joshua V. Dillon, Rif A. Saurous, Kevin Murphy]
year: 2018
venue: "ICML 2018"
arxiv: "1711.00464"
summary: "Derives variational bounds on input-latent mutual information, interprets the ELBO as a point on a rate-distortion curve, and shows that rich model families contain autodecoders and autoencoders with the same ELBO."
review: draft
---

## What it shows

- Variational lower and upper bounds on the mutual information between the observation and the latent variable, and a rate-distortion characterization of the tradeoff between compression and reconstruction (Section 2, Appendix D).
- The evidence lower bound is minus the sum of distortion and rate and corresponds to a point of slope one on the rate-distortion curve; along the diagonal of the optimal curve all points have $\beta=1$ and the same ELBO, so the ELBO and marginal likelihood cannot distinguish an autodecoder that ignores $z$ from an autoencoder that uses $z$ in the infinite model family (Section 2).

> [!notation]
> - $\beta$ — the weight of the KL term in the beta-weighted objective.
> - $z$ — the latent variable.
- In a finite model family, the slope-one point depends on the architecture and relative powers of encoder, decoder and marginal; the $\beta$-VAE objective with general $\beta$ moves along the curve without changing the architecture (Section 2).
- Experiments on a toy binary-latent model and on MNIST show that a flexible VAE trained on the ELBO can fit the data while giving the latent nearly no information, and that at $\beta=1$ only one of twelve tested architectures achieved a semantic encoder (Sections 4 and 5, Figure 4).
- A target-rate constraint can train flexible autoregressive decoders not to ignore the latent (Sections 1 and 4).

## Limits

The statement about identical ELBO is made for the unrestricted model family and the rate-distortion objective; the finite-family section says the location of the ELBO optimum depends on architecture without proving a general rule for deep networks. The toy model uses knowledge of the true mutual information to set the target rate, which the source says is the only information leaked to the target-rate method (Section 4). The experiments are on small image and synthetic tasks.
