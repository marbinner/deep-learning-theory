---
type: open-problem
summary: "When does an expressive decoder make training favor a collapsed latent variable because the latent-free solution lowers training loss faster, even though using the latent would improve test likelihood?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When can an expressive decoder lower its training loss faster by ignoring a latent variable even though using it would improve test likelihood?

## The question

The question is the one the Open problems hub poses: when can an expressive decoder lower its training loss faster by ignoring a latent variable even though using it would improve test likelihood? No paper opened for this page states this as a conjecture, and this page states no conjecture of its own. At a parameter value, [[The posterior collapses if and only if the latent variable is not identifiable]] states that non-identifiability of the local latent variables is equivalent to posterior collapse for the exact posterior.

Each paper states limits on what its own result covers. [[chen2017variational]] says the information preference property is an asymptotic view that only holds when the variational lower bound can be optimized well (Section 2.2). [[alemi2018fixing]] states its equal-ELBO result for the infinite model family and says that in the finite model family the slope-one point is a sensitive function of the architecture and the relative powers of the encoder, decoder and marginal (Section 2). [[lucas2019dont]] proves its linear VAE results for linear Gaussian models and reports experiments on deep nonlinear Gaussian VAEs on MNIST and CelebA (Sections 4.2 and 6.2). [[wang2022posterior]] says that its theory only deals with the landscape and that it is unclear how the dynamics of gradient-based methods could contribute to the collapse problem (Section 6). [[ichikawa2023learning]] says its analysis is based on one-pass SGD, in which each data point is used only once, and that real-world data-generation processes and VAEs are more complex than the spiked covariance model and linear VAE it analyzes (Section 6). [[he2019lagging]] reports a synthetic sequence experiment and density-estimation experiments on Yahoo, Yelp and OMNIGLOT (Sections 3 and 6.1).

## What is known

**An expressive decoder can make the latent uninformative at an optimum.** Chen et al. derive the information-preference observation for a variational autoencoder whose decoder can model the data distribution without the latent variable ([[chen2017variational]], Section 2.2):

![[An expressive decoder lets the optimal posterior ignore the latent variable]]

The source says the information preference property is an asymptotic view that only holds when the variational lower bound can be optimized well, and that it is not proposing it as an alternative to free bits or KL annealing ([[chen2017variational]], Section 2.2).

Alemi et al. state that the evidence lower bound alone and the marginal likelihood cannot distinguish an autodecoder that makes no use of the latent variable from an autoencoder that makes large use of it in the infinite model family ([[alemi2018fixing]], Section 2):

![[The ELBO cannot distinguish an autodecoder from an autoencoder in a rich model family]]

In the finite model family, the source says that the evidence lower bound targets a single point along the rate-distortion curve, the point with slope one, and that exactly where this point lies is a sensitive function of the architecture and the relative powers of the encoder, decoder and marginal ([[alemi2018fixing]], Section 2).

**Linear Gaussian models.** Lucas et al. show that for a linear Gaussian variational autoencoder the evidence lower bound introduces no additional local maxima to probabilistic PCA, whose stationary points with zero decoder columns correspond to posterior collapse and whose stability depends on the observation variance ([[lucas2019dont]], Sections 4.1 and 4.2):

![[The ELBO of a linear VAE adds no local maxima to probabilistic PCA]]

Wang and Ziyin give an exact condition for complete collapse at the global minimum of a linear latent variable model, in terms of the singular values of the whitened input-target cross-covariance, the KL weight and the decoder standard deviation ([[wang2022posterior]], Theorem 1):

![[A linear latent variable model fully collapses at its global minimum when the largest signal is below the prior penalty]]

**Training dynamics.** He et al. track posterior means on a synthetic sequence task and report that in basic VAE training the approximate posterior lags behind the model posterior in early training and the run converges to the collapsed local optimum, while aggressive inference-network updates avoid collapse; on Yahoo, Yelp and OMNIGLOT they report that their method avoids collapse without annealing and outperforms strong autoregressive baselines on held-out likelihood ([[he2019lagging]], Sections 3 and 6):

![[Optimizing the inference network aggressively avoids posterior collapse and improves held-out likelihood in VAEs]]

The source measures held-out likelihood by negative log likelihood estimated with 500 importance-weighted samples and reports mutual information, KL divergence and active units with five random restarts ([[he2019lagging]], Section 6.1). The source's conclusion is that the problem lies with the lagging inference network in the initial stages of training and that aggressively optimizing the inference network with more updates before reverting to basic VAE training addresses it (Section 7).

Ichikawa and Hukushima prove that in the large-input-dimension limit the macroscopic dynamics of a linear VAE trained by one-pass SGD converge to deterministic ODEs, and find a threshold on the KL weight above which the collapsed fixed point is locally stable ([[ichikawa2023learning]], Theorems 4.2 and 5.1):

![[In a linear VAE with spiked-covariance data, one-pass SGD collapses above a threshold on the KL weight]]

The source says that when the KL weight exceeds the threshold, posterior collapse is inevitable regardless of the learning time (Section 5.2); its generalization error measures recovery of the signal direction, and its analysis is for the linear VAE, one-pass SGD, the small-learning-rate limit and the large-input-dimension limit (Sections 3, 5.2 and 6).

## What a solution would have to show

The sources state the following limits on what their results cover.

- **Information preference is asymptotic.** [[chen2017variational]] says the information preference property is an asymptotic view that only holds when the variational lower bound can be optimized well, and that it does not propose it as an alternative to free bits or KL annealing (Section 2.2).
- **The infinite model family and finite architecture.** [[alemi2018fixing]] states its equal-ELBO statement for the infinite model family, and says that in the finite model family the slope-one point is a sensitive function of the architecture and the relative powers of the encoder, decoder and marginal (Section 2).
- **Linear theorems and nonlinear encoders.** [[lucas2019dont]] proves its local-maximum statement for the linear Gaussian VAE, reports experiments on deep nonlinear Gaussian VAEs on MNIST and CelebA, and says that with a linear decoder and a nonlinear encoder, Corollary 1 and Theorem 1 no longer hold in general and new stationary points may be introduced (Sections 4.2, 6.1 and 6.2). [[wang2022posterior]] says its theory only deals with the landscape and that it is unclear how the dynamics of gradient-based methods could contribute to the collapse problem (Section 6).
- **One-pass SGD and model complexity.** [[ichikawa2023learning]] says its analysis is based on one-pass SGD, where each data point is used only once, and that real-world data-generation processes and VAEs are more complex than its spiked covariance data model and linear VAE (Section 6).
- **Empirical scope.** [[he2019lagging]] reports a synthetic sequence experiment and density-estimation experiments on Yahoo, Yelp and OMNIGLOT with the LSTM and PixelCNN architectures of Section 6.1 (Sections 3 and 6.1).

## Approaches tried

**Information-theoretic accounts of the optimum.** [[chen2017variational]] uses bits-back coding to argue that an expressive autoregressive decoder models locally what it can, leaving information to the latent only when the decoder cannot model it, and proposes a variational lossy autoencoder to place information explicitly; the source says the information preference property is an asymptotic view that holds only when the variational lower bound can be optimized well (Section 2.2). [[alemi2018fixing]] derives bounds on input-latent mutual information, reads the evidence lower bound as a point on a rate-distortion curve, shows that a rich family contains autodecoders and autoencoders with the same bound in the infinite model family, and proposes a target-rate constraint to keep a powerful decoder using its latent; for a finite model family, the source says the slope-one point is a sensitive function of architecture and the relative powers of encoder, decoder and marginal (Section 2).

**Linear landscape and global minima.** [[lucas2019dont]] maps linear VAEs to probabilistic PCA, shows that large observation variance can make collapsed stationary points local maxima of the marginal likelihood, and proves that the linear VAE bound adds no extra local maxima; the source states that its linear results are for linear Gaussian VAEs and that nonlinear encoders can introduce new stationary points not covered by them (Sections 4.2, 6.1 and 6.2). [[wang2022posterior]] computes the global minimum of a linear latent variable model and finds the collapse threshold in terms of the signal singular values, the KL weight and the decoder variance; the source says its theory only deals with the landscape and that it is unclear how the dynamics of gradient-based methods could contribute to the collapse problem (Section 6).

**Training dynamics.** [[ichikawa2023learning]] proves convergence of the macroscopic dynamics of a linear VAE trained by one-pass SGD to deterministic ODEs in the high-dimensional limit, finds the threshold on the KL weight beyond which the collapsed fixed point is locally stable, and analyzes superfluous latent coordinates and KL annealing; the source lists as limitations that its analysis is based on one-pass SGD, with each data point used once, and that real-world data-generation processes and VAEs are more complex than its data model and linear VAE (Section 6). [[he2019lagging]] studies nonlinear text and image models and a synthetic sequence task, reports that a lagging inference network drives basic training toward collapse, and reports empirically that aggressively optimizing the inference network avoids collapse and improves held-out likelihood; the source reports that its procedure is about two to three times slower than basic VAE training (Section 6.3) and concludes that the problem lies with the lagging inference network in the initial stages of training (Section 7).
