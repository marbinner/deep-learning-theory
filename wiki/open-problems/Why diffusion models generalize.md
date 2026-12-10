---
type: open-problem
summary: "Why a diffusion model trained on a finite sample generates new samples instead of the empirical score that its objective is minimized by, and what the proposed mechanisms do and do not explain."
home: "[[Open problems]]"
prerequisites: ["[[Score matching]]", "[[Diffusion models]]", "[[Generalization and memorization in diffusion models]]"]
status: open
review: draft
---

> [!open]
> The denoising objective of a diffusion model is minimized by the score of the noised empirical distribution, which reproduces the training set, and a model trained on a large enough sample generates new samples instead. Which part of the training — the function class, the optimizer and its stopping time, or the size of the training set — keeps the learned score away from that optimum, and what distribution does the reverse process then generate?

**Why diffusion models generalize** is the question of what stands between the optimum of the denoising objective and the function that a diffusion model learns in practice. The question is sharper than the corresponding one for a classifier, because the optimum of the objective is known: with enough capacity and an exact minimizer, the best denoiser is the one that memorizes the training set ([[gu2025memorization]]). What a trained model does instead depends on the function class it is confined to and on the point that the optimizer reaches inside it, and the sources on this page characterize that point only for a kernel method and for a Gaussian mixture.

## The question

No source on this page states the question as a single conjecture, so this page writes no conjecture of its own for it. The question is nevertheless precise enough that an answer could be recognized: a statement, for a named architecture and a named training procedure, of either a lower bound on the distance between the learned score and the score of the empirical distribution, or the distribution that the reverse process generates, with the conditions under which it holds and without assuming the conclusion.

The wiki holds the obstacle as a statement and two kinds of partial answer. The obstacle is a theorem about the minimizer of the objective, and it is the reason the question exists ([[gu2025memorization]]). The partial answers are empirical regularities of trained image models at the sizes that can be trained ([[kadkhodaie2024generalization]]; [[gu2025memorization]]) and an exact theory of a kernel denoiser in a proportional high-dimensional limit ([[latourellevigeant2026generalization]]). Neither gives a statement about a deep network that says what it learns: the first measures trained image models and offers an empirical account of what they represent, and the second proves a theory for a kernel denoiser. The two answer different questions: the first asks whether the learned function depends on the particular sample, the second what a gradient-flow trajectory reaches.

## What is known

The obstacle is exact. With a score model of sufficient capacity, the minimizer of denoising score matching at every noise level is the score of the noised empirical distribution, and the reverse process that uses it samples training examples ([[gu2025memorization]]).

![[The optimal denoising score reproduces the training set]]

That result does not say that a trained diffusion model memorizes, and the source says why: the objective is non-convex in the parameters, and reaching the minimizer needs capacity that training need not use. The explanations below are of two kinds: why the trained model is not the minimizer, and why its function class cannot be one.

The first regularity is in the size of the training set. On CIFAR-10, an EDM model that memorizes at a thousand images does not memorize at fifty thousand, and the ratio rises with training time at a fixed size ([[gu2025memorization]]).

![[Memorization of a diffusion model falls as the training set grows]]

The second regularity is that the learned function stops depending on the sample. Two UNet denoisers trained on non-overlapping subsets of a hundred thousand face images each learn nearly the same score and generate nearly identical samples, which are not copies of either training set ([[kadkhodaie2024generalization]]).

![[Denoisers trained on disjoint subsets learn the same model at a large sample size]]

The source calls this vanishing model variance and reads it as generalization. The reading is a definition of generalization as stability with respect to the sample, not as a small distance to the true density, and the source says that model bias is measured separately ([[kadkhodaie2024generalization]]).

The exact theory is for a kernel denoiser trained by gradient flow. At proportional sample and dimension, with a log-Sobolev data distribution and a smooth inner-product kernel, the training and test risks of the whole trajectory follow explicit deterministic equivalents, and the test risk is smallest at a training time of order the dimension, before the fit overshoots ([[latourellevigeant2026generalization]]).

![[The test risk of gradient-flow kernel denoising score matching is smallest at a training time of order the input dimension]]

The mechanism is exact: a model stopped at that time has learned a shrinkage of the sample covariance, not the empirical score, and the source locates the memorizing endpoint at a super-polynomial training time ([[latourellevigeant2026generalization]]). The mechanism is one of the optimization, but the kernel's curvature sets its timescale: with positive curvature a kernel trained longer memorizes, while a linear kernel never interpolates, and larger curvature overfits earlier (Section 3.2).

The theory also says what it cannot explain. When the reverse process is driven by the fitted kernel score for a schedule whose training time is at most a power of the dimension slightly above one, the generated distribution is approximately Gaussian, with a covariance that depends on the data only through its covariance matrix ([[latourellevigeant2026generalization]]).

![[A lazily trained diffusion model generates a Gaussian distribution]]

In this regime the generated law is Gaussian, which the source gives as the limitation of lazy models ([[latourellevigeant2026generalization]]); the theory therefore does not explain how structured data are generated. The source is explicit that escaping the Gaussian law needs feature learning, architectural structure or genuinely low-dimensional data, and it leaves those to future work.

A different answer is proposed for the capacity of the model. Buchanan, Pai, Ma and De Bortoli hypothesize a loss weighting under which a trained denoiser memorizes exactly when the training loss of a partially memorizing denoiser of the same size is no larger than that of a generalizing one ([[buchanan2025edge]]).

![[A trained denoiser memorizes when the partially memorizing denoiser has the lower training loss]]

The hypothesis is not proved. The source tests it in a laboratory of Gaussian mixtures, where a denoiser is itself a Gaussian mixture with as many components as it has parameters ([[buchanan2025edge]]).

![[A Gaussian mixture denoiser memorizes above four fifths of the sample size]]

The transition sits at about four fifths of the number of training samples, and its location is predicted from the two training losses, with the loss weighting fitted over the settings of the experiment ([[buchanan2025edge]]). The laboratory is not a deep network, and the paper calls the extension to intrinsic dimensionality and partial data replication future work.

## What a solution would have to show

A solution would be a statement about a trained deep network, not about a kernel method or a Gaussian mixture. It would name the architecture, the optimizer with its schedule, and the sample size, and it would say either what the learned score is close to, or which distribution the reverse process generates.

It would have to relate the score to the generated distribution directly. In the kernel theory the two come apart: the score error stays of constant order while the generated law is Gaussian, because a reverse trajectory stays nearly orthogonal to every training sample ([[latourellevigeant2026generalization]]). A bound on score error alone therefore does not answer the question at the sizes where the theory applies, and a solution that certifies generation from a small score error would be stronger than what the source proves there.

It would have to account for the training time. The exact account attributes the absence of memorization to a finite training time ([[latourellevigeant2026generalization]]), while practical diffusion models are trained for many epochs and memorization still recedes as the training set grows ([[gu2025memorization]]). The candidate mechanisms are the capacity of the model, as the laboratory of [[buchanan2025edge]] proposes, and the inductive bias of the architecture, as the harmonic analysis of [[kadkhodaie2024generalization]] proposes; neither source states a law for the transition size in terms of the architecture, the image size and the data.

A solution would also have to explain why the answer is not a Gaussian. Any account that ends in a linear or kernel estimator generates at most a Gaussian in the proportional regime ([[latourellevigeant2026generalization]]), so the mechanism that makes an image model generate images and not Gaussians is not in that family, and a solution for deep networks would have to identify it.

## Approaches tried

**Early stopping and the training trajectory.** The kernel theory computes the whole gradient-flow trajectory and finds three phases: a spectral estimator that generalizes, a phase in which the training loss vanishes while the population risk stays at the risk of the pure-noise score, and a phase at super-polynomial time in which the empirical Bayes denoiser is reached ([[latourellevigeant2026generalization]]). This is the only approach on the page that proves a statement about the learned score and the generated distribution together, and its reach is the lazy regime. The empirical counterpart is that memorization rises with training time at a fixed sample size ([[gu2025memorization]]).

**Capacity and the comparison of training losses.** The laboratory of [[buchanan2025edge]] compares the training loss of a partially memorizing denoiser with that of a generalizing one and predicts the model size at which the comparison reverses, which is where the transition is observed in its experiments ([[buchanan2025edge]]). Its appeal is that it reduces the question to two losses on the training sample, and its limit is that both denoisers are Gaussian mixtures and the comparison is an asymptotic approximation; the hypothesis itself is stated for any trained denoiser and is not proved.

**The inductive bias of the architecture.** [[kadkhodaie2024generalization]] measures trained denoisers directly and finds that the eigenvectors of their Jacobian form a geometry-adaptive harmonic basis, in which images are sparse, and that two models trained on disjoint subsets of a large set converge to nearly the same function and generate nearly identical samples. This is the only approach on the page that reports what a trained image model represents, and it is empirical: the source gives no theorem that a trained denoiser converges to such a basis, and no law for the sample size at which the agreement appears.

**The size of the training set.** Memorization falls as the training set grows, in the experiments of [[gu2025memorization]] and of [[kadkhodaie2024generalization]], and the transition size depends on the architecture, the image size and the distribution. This is a regularity to be explained, not a mechanism: neither source states a law for the transition size, and the kernel theory's proportional regime turns the sample size into a ratio with the dimension rather than a separate axis ([[latourellevigeant2026generalization]]).
