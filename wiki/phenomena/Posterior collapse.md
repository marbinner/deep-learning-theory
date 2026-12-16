---
type: phenomenon
summary: "In a variational autoencoder the approximate posterior of some or all latent coordinates stays at the prior, so the decoder ignores them."
home: "[[Phenomena]]"
prerequisites: ["[[Variational autoencoders]]", "[[Evidence lower bound]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Variational autoencoders often train to a solution in which the approximate posterior of some or all latent coordinates equals or closely matches the prior, and the decoder then ignores the information those coordinates could carry.

**Posterior collapse** is the failure mode of a variational autoencoder in which the [[Posterior collapse (definition)|posterior]] of the latent variable, or of a subset of its coordinates, stays close to the prior and the decoder learns to ignore the latent. [[he2019lagging]] describe it as a degenerate local optimum of the evidence lower bound in which both the approximate and the model posterior equal the prior, and separate model collapse, where the model posterior equals the prior, from inference collapse, where the approximate posterior does. [[lucas2019dont]] describe it as the variational posterior closely matching the prior for a subset of latent variables. It matters because the latent variable is the representation the variational autoencoder is meant to learn: when the posterior collapses, the latent provides no summary of the observation ([[he2019lagging]], Section 1; [[wang2023posterior]], Section 2.1).

## The phenomenon

[[he2019lagging]] report that basic VAE training converges to the collapsed local optimum on a synthetic sequence task. On the Yahoo and Yelp text benchmarks, their basic VAE has zero KL divergence, mutual information and active units, and they report that their SA-VAE baseline without annealing suffers from posterior collapse on both datasets ([[he2019lagging]], Section 3.2, Section 6.2 and Table 1). [[lucas2019dont]] measure the phenomenon in deep Gaussian VAEs on MNIST and CelebA and report that large initial observation variance gives a variational distribution close to the prior, with the number of collapsed latent dimensions sensitive to the initialization even when the variance is learned:

![[Large initial observation variance accompanies posterior collapse in deep Gaussian VAEs]]

The source defines a latent dimension as collapsed when its approximate posterior is close to the prior for almost every input. It varies fixed values of the observation variance and also learns it from different initializations, and reports that the number of collapsed dimensions is sensitive to the initialization of the observation variance even when it is learned ([[lucas2019dont]], Section 6.2).

## The smallest model that shows it

The smallest setting in which posterior collapse has an exact analysis is the linear Gaussian variational autoencoder, where the model reduces to probabilistic PCA. In that model a stationary point whose decoder has zero columns is a collapsed solution for the omitted latent coordinates, and [[lucas2019dont]] show that the evidence lower bound does not introduce additional local maxima beyond those of the probabilistic PCA marginal likelihood:

![[The ELBO of a linear VAE adds no local maxima to probabilistic PCA]]

The source analyses the stability of these zero-column stationary points as a function of the observation variance: when the variance is fixed and large, a collapsed stationary point can be a local maximum of the log marginal likelihood, and with the variance learned the local maxima of the non-degenerate case become saddle points ([[lucas2019dont]], Section 4.1 and Appendix A).

In a linear Gaussian latent-variable model with a beta-weighted bound, [[wang2022posterior]] compute the global minimum explicitly and give a condition for collapse. The global minimum has complete posterior collapse exactly when the largest singular value of the whitened input-target cross-covariance is at most a penalty set by the KL weight and the decoder standard deviation:

![[A linear latent variable model fully collapses at its global minimum when the largest signal is below the prior penalty]]

The source reads the condition as a competition between the likelihood and the regularization of the latent mean, shows that the square root of the KL weight and the decoder standard deviation enter only through their product, and gives the corresponding condition for partial collapse ([[wang2022posterior]], Section 4.2 and Section 4.5).

## Explanations

**Non-identifiability of the latent variable.** [[wang2023posterior]] give an equivalence between collapse of the exact posterior and non-identifiability of the local latent variables at a parameter value:

![[The posterior collapses if and only if the latent variable is not identifiable]]

The theorem is for the exact posterior at a fixed parameter value, and the source reads it as saying that collapse mainly arises from the model and the data rather than from inference or optimization ([[wang2023posterior]], Section 2.1). It also notes that a restrictive variational family can make an approximate posterior collapse when the exact posterior does not ([[wang2023posterior]], Section 2).

**Optimization and the observation variance.** [[lucas2019dont]] argue that the evidence lower bound is not the cause of collapse in the linear setting: the log marginal likelihood itself has collapsed stationary points, and the evidence lower bound adds no local maxima of its own. Their empirical results connect the observation variance to collapse in deep Gaussian VAEs ([[lucas2019dont]], Sections 4.1, 4.2 and 6.2). [[wang2022posterior]] find that learning the encoder variance does not change the collapse condition in their linear model, and that making the decoder variance learnable also leaves cases with and without collapse ([[wang2022posterior]], Sections 4.3 and 4.4).

**Training dynamics.** [[he2019lagging]] propose a dynamic explanation: in basic VAE training the approximate posterior lags behind the moving model posterior in the early stages, and the model is then driven to ignore the latent; aggressively optimizing the inference network before each generator update avoids collapse in their experiments:

![[Optimizing the inference network aggressively avoids posterior collapse and improves held-out likelihood in VAEs]]

The source measures the posterior means on its synthetic task and concludes that the problem lies with the lagging inference network in the initial stages of training ([[he2019lagging]], Sections 3 and 7). In the high-dimensional limit of a linear VAE trained by one-pass stochastic gradient descent, [[ichikawa2023learning]] prove that the macroscopic dynamics converge to deterministic differential equations and find a threshold on the KL weight above which the collapsed fixed point is locally stable:

![[In a linear VAE with spiked-covariance data, one-pass SGD collapses above a threshold on the KL weight]]

The source reads this as posterior collapse that cannot be escaped however long training runs once the KL weight exceeds the signal strength plus the noise variance ([[ichikawa2023learning]], Section 5.2).

## How robust is it?

The phenomenon is reported across non-linear VAEs on text and image data, and the linear analyses apply to a restricted model. [[he2019lagging]] report collapse in their basic VAE on the synthetic sequence task and on the Yahoo and Yelp text benchmarks, and report that aggressive inference-network updates avoid collapse without annealing on the Yahoo, Yelp and OMNIGLOT benchmarks, with single-layer LSTM text models and a ResNet encoder with a gated PixelCNN decoder for images ([[he2019lagging]], Sections 3, 6.1 and 6.2). [[lucas2019dont]] report the association between observation variance and collapse in deep Gaussian VAEs with two hidden layers on MNIST and a convolutional network on CelebA, and state that their linear theorems do not all carry over to non-linear encoders: with a linear decoder and a non-linear encoder, their Corollary 1 and Theorem 1 no longer hold in general and new stationary points may appear ([[lucas2019dont]], Sections 4.2, 6.1 and 6.2).

The linear theorems give exact conditions only for the linear Gaussian model. [[wang2022posterior]] prove their collapse condition for the global minimum of a linear latent-variable model, and report numerical experiments on non-linear VAEs fitted to synthetic regression and MNIST data that agree with the predicted thresholds ([[wang2022posterior]], Section 4.2 and Section 5). [[ichikawa2023learning]] prove that in the limit of large input dimension the macroscopic state of one-pass stochastic gradient descent follows deterministic differential equations under assumptions (A.1)–(A.4), analyze the fixed points in the small-learning-rate limit, and report numerical simulations with finite input dimension ([[ichikawa2023learning]], Sections 4 and 5) and limitations of that setting (Section 6).

The remedies also have limits reported by their sources. [[he2019lagging]] report that their aggressive inference procedure is about two to three times slower than basic VAE training, and that KL annealing alone still collapsed in their standard schedule while slower annealing schedules avoided collapse without giving better predictive log-likelihood than their method ([[he2019lagging]], Sections 6.3 and 6.5 and Appendix E). [[lucas2019dont]] report that KL annealing gives temporary relief from collapse in their MNIST experiments when the observation variance is fixed, and that the collapsed solution returns as the KL weight increases ([[lucas2019dont]], Appendix E.1). [[wang2022posterior]] note that a small KL weight or a small decoder standard deviation prevents collapse but can make the parameter norms large and hurt optimization and generalization ([[wang2022posterior]], Section 4.2).

## What is not understood

[[lucas2019dont]] prove their results for the linear Gaussian model and report experiments on deep Gaussian VAEs; they state that non-linear encoders can introduce stationary points not covered by the linear analysis ([[lucas2019dont]], Sections 6.1 and 6.2). [[wang2022posterior]] state that their theory describes the landscape of a linear model and that how gradient-based dynamics contribute to collapse is unclear in general ([[wang2022posterior]], Section 6). [[ichikawa2023learning]] list as limitations that their analysis uses one-pass stochastic gradient descent and that real-world data generation and VAEs are more complex than their spiked-covariance data and linear model ([[ichikawa2023learning]], Section 6).

There are also limits to these explanations and to how collapse is measured. [[wang2023posterior]] note that a restrictive variational family can collapse an approximate posterior that the exact posterior does not, and that injectivity of the likelihood makes the latent identifiable but does not guarantee that the latents and parameters are jointly identifiable ([[wang2023posterior]], Sections 2 and 5). [[he2019lagging]] find that changing the encoder learning rate alone still leads to collapse in their Yelp experiments, while aggressive optimization of the inference network avoids it ([[he2019lagging]], Appendix F). [[lucas2019dont]] note that posterior collapse had not been consistently defined or measured across the literature, and introduce a threshold-based measure for their experiments ([[lucas2019dont]], Section 6.2). The open question of when an expressive decoder makes training favour a collapsed latent even though using it would improve test likelihood is discussed on [[Latent variables ignored by a decoder]].
