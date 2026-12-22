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

**Why diffusion models generalize** is the question of what stands between the optimum of the denoising objective and the function that a diffusion model learns in practice. The question is sharper than the corresponding one for a classifier, because the optimum of the objective is known: with enough capacity and an exact minimizer, the best denoiser is the one that memorizes the training set ([[gu2025memorization]]). What a trained model does instead depends on the function class it is confined to and on the point that the optimizer reaches inside it, and the sources on this page characterize that point only for models much simpler than a deep network: a kernel method, a linear denoiser, a single neuron and a Gaussian mixture.

## The question

No source on this page states the question as a single conjecture, so this page writes no conjecture of its own for it. The question is nevertheless precise enough that an answer could be recognized: a statement, for a named architecture and a named training procedure, of either a lower bound on the distance between the learned score and the score of the empirical distribution, or the distribution that the reverse process generates, with the conditions under which it holds and without assuming the conclusion.

The wiki holds the obstacle as a statement and three kinds of partial answer. The obstacle is a theorem about the minimizer of the objective, and it is the reason the question exists ([[gu2025memorization]]).

- **Regularities of trained image models** at the sizes that can be trained: how much they copy, whether two of them agree, and what they know early in training ([[kadkhodaie2024generalization]]; [[gu2025memorization]]; [[hunt2026exact]]; [[wang2026random]]).
- **Theories of training** for simple denoisers: a kernel, whose features are fixed, on a fixed training set ([[latourellevigeant2026generalization]]; [[urfin2026first]]), and one neuron, which learns a feature, on fresh samples ([[bardone2026theory]]).
- **Theories of denoisers that are not trained** but computed from the training set: one that sees only part of the noisy image ([[hunt2026exact]]), and the best linear one ([[wang2026random]]).

None of them is a theorem about a deep network that says what it learns. They also answer different questions. The first kind asks whether the learned function depends on the particular sample, the second what training reaches and when, the third what a restricted function can and cannot store.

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

A second calculation for lazily trained denoisers gives a learning time and a later time side by side. Its training set is fixed, and each example has a fixed number of noise copies that are drawn once, before training ([[urfin2026first]]).

![[A lazily trained denoiser learns the covariance of the data before the noise of its training copies by a factor n over d]]

The delay between the two groups of modes grows with the number of examples per dimension, $n/d$. Three things limit what this says. It is derived with the replica method and not proved. Its features are fixed. And it is about modes of a kernel: the source reads the learning of the second group as the start of memorization, and has no theorem that the generated samples are copies at that time. It adds that full memorization, with a score that reproduces the training set, needs a sample size above every power of $d$ in this theory (Section 2.3). In the theorem above, where the noise is averaged, fitting the training loss and reproducing the training set are two stages far apart. For a sample size between two powers of $d$ the same source finds that the data are learned [[Between two powers of the dimension a lazily trained denoiser learns degree by degree and the noise of its copies last|degree by degree, and the noise last]].

For a network that learns a feature there is a theorem on what is learned first, in the smallest case ([[bardone2026theory]]). The denoiser has one neuron, and every step of training uses a new example.

![[A single-neuron denoiser learns a covariance spike long before an independent cumulant spike]]

The theorem gives learning times. At a learning rate $\eta$ small against $1/d$, a direction that shows in the covariance of the data is found after slightly more than $1/\eta$ steps, which can be nearly linear in $d$. A direction that shows only in higher statistics, and is independent of the first, is not found before the smaller of $1/(\eta^2 d)$ and $d^3$ steps. There is no memorizing time: no example is used twice, so there is no fixed training set to copy.

An experiment carries the picture of the two groups of modes to a network whose kernel changes during training ([[urfin2026first]]).

![[Damping the small eigenvalues of its tangent kernel keeps a U-Net denoiser from copying its training faces]]

This is the only result on the page that acts on the supposed cause of memorization in a network outside the lazy regime. It is one network on 256 images, so it does not say how the time at which copying starts grows with $n$. With a fixed convolutional kernel the corresponding threshold does grow [[The rank at which a convolutional kernel denoiser starts copying training faces grows in proportion to the sample size|in proportion to $n$]].

What an image model knows before it copies has been measured in three ways. For about a thousand steps a U-Net does [[A U-Net denoiser fits real images no better than Gaussian samples for its first thousand steps|no better on images than on Gaussian samples with their mean and covariance]] ([[bardone2026theory]]). Its generated images [[A U-Net denoiser approaches the linear denoiser of its training faces and later drifts away|first approach those of the best linear denoiser and later leave them]] ([[wang2026random]]). And its images early in training are close to those of [[Image diffusion models agree best with a patch-restricted Bayesian denoiser early in training|a denoiser that sees only patches]] ([[hunt2026exact]]). The page [[Generalization and memorization in diffusion models]] shows these results.

Two theories explain without any training why a restricted denoiser does not depend much on its training set. A denoiser that sees only part of the noisy image memorizes [[An information-restricted denoiser memorizes when its observation carries more information than the log of the sample size|only when what it sees carries more information than the logarithm of the sample size]], and otherwise [[Information-restricted denoisers built from two independent training sets converge to the same function|two training sets give the same function]] ([[hunt2026exact]]). The best linear denoiser depends on the training set only through its mean and covariance, and [[Optimal linear denoisers of two training sets differ most in directions whose variance matches the renormalized noise|the difference between two training sets]] can be computed ([[wang2026random]]). Neither theory says that a trained network is restricted in one of these ways.

A different answer is proposed for the capacity of the model. Buchanan, Pai, Ma and De Bortoli hypothesize a loss weighting under which a trained denoiser memorizes exactly when the training loss of a partially memorizing denoiser of the same size is no larger than that of a generalizing one ([[buchanan2025edge]]).

![[A trained denoiser memorizes when the partially memorizing denoiser has the lower training loss]]

The hypothesis is not proved. The source tests it in a laboratory of Gaussian mixtures, where a denoiser is itself a Gaussian mixture with as many components as it has parameters ([[buchanan2025edge]]).

![[A Gaussian mixture denoiser memorizes above four fifths of the sample size]]

The transition sits at about four fifths of the number of training samples, and its location is predicted from the two training losses, with the loss weighting fitted over the settings of the experiment ([[buchanan2025edge]]). The laboratory is not a deep network, and the paper calls the extension to intrinsic dimensionality and partial data replication future work.

## What a solution would have to show

A solution would be a statement about a trained deep network, not about a kernel method, a linear denoiser, a single neuron or a Gaussian mixture. It would name the architecture, the optimizer with its schedule, and the sample size, and it would say either what the learned score is close to, or which distribution the reverse process generates.

**It would have to contain a learning time and a memorizing time.** The experiments suggest that a network first learns the distribution and copies its training set only later. A theorem that says so needs five things together:

1. a network whose features are trained;
2. a fixed training set of $n$ examples that is used again and again, with the noise either drawn anew at each step, as in practice, or frozen;
3. a learning time: a number of steps after which the score is close to that of the data distribution, beyond its mean and covariance, at the noise levels that generation uses;
4. a memorizing time: a number of steps before which the generated samples are not copies of the training set, and after which they are, with the ratio of the two times as a function of $n$, $d$ and the size of the network;
5. a step from the score to the generated distribution at both times.

Each source has some of the five.

| Source | What is trained | Training set | Learning time | Memorizing time | Generated samples |
| --- | --- | --- | --- | --- | --- |
| [[latourellevigeant2026generalization]] | a kernel: no features | fixed, noise averaged | order $d$, for the covariance only | not at any time up to a power of $d$ that the kernel sets; reached as time goes to infinity | proved Gaussian, for times up to just above $d$ |
| [[urfin2026first]] | a kernel: no features | fixed, noises frozen | order one in its units | order $n/d$ in the same units, for the modes that carry the noises | none proved |
| [[bardone2026theory]] | one neuron: one feature | a new example at each step | slightly more than $1/\eta$ steps for a direction in the covariance; not before the smaller of $1/(\eta^2 d)$ and $d^3$ for one in higher statistics alone | none | none |
| [[hunt2026exact]] | nothing | fixed | none | none: a boundary in the sample size and the noise level | not in general |
| [[wang2026random]] | a linear map, taken at the optimum | fixed, noise averaged | none | none: a linear map cannot copy | mean and variance calculated |

The gap is therefore not one missing estimate. The sources with a fixed training set have fixed features or no training, and the source with a trained feature has no fixed training set. [[urfin2026first]] says that a rigorous treatment of the feature-learning regime remains open (Section 4). A first step would be to reuse a fixed training set in the one-neuron problem. One neuron cannot store a training set, so the step after it is a network that is wide enough to do so.

It would have to relate the score to the generated distribution directly. In the kernel theory the two come apart: the score error stays of constant order while the generated law is Gaussian, because a reverse trajectory stays nearly orthogonal to every training sample ([[latourellevigeant2026generalization]]). A bound on score error alone therefore does not answer the question at the sizes where the theory applies, and a solution that certifies generation from a small score error would be stronger than what the source proves there.

It would have to account for the training time. The exact account attributes the absence of memorization to a finite training time ([[latourellevigeant2026generalization]]), while practical diffusion models are trained for many epochs and memorization still recedes as the training set grows ([[gu2025memorization]]). The candidate mechanisms are the capacity of the model, as the laboratory of [[buchanan2025edge]] proposes, and the inductive bias of the architecture, as the harmonic analysis of [[kadkhodaie2024generalization]] proposes; neither source states a law for the transition size in terms of the architecture, the image size and the data. A memorizing time that grows with $n$ would fit both facts, since a longer training is then needed to copy a larger set. The calculation of [[urfin2026first]] has such a time for a kernel. The same source reports that two earlier papers find, for trained diffusion models, a long window before memorization that grows with $n$ (Appendix C.2). No theorem on this page derives such a time for a network that learns features.

A solution would also have to explain why the answer is not a Gaussian. A linear denoiser generates a Gaussian at every sample size ([[wang2026random]]), and so does an early-stopped denoiser with an inner-product kernel in the proportional regime ([[latourellevigeant2026generalization]]). The mechanism that makes an image model generate images is not in that family at those sizes, and a solution for deep networks would have to identify it. Fixed features do not rule it out: a convolutional kernel that has the structure of images built in [[The rank at which a convolutional kernel denoiser starts copying training faces grows in proportion to the sample size|does generate new faces]] at a few thousand training images ([[urfin2026first]]).

## Approaches tried

**Early stopping and the training trajectory.** The kernel theory computes the whole gradient-flow trajectory and finds three phases: a spectral estimator that generalizes, a phase in which the training loss vanishes while the population risk stays at the risk of the pure-noise score, and a phase at super-polynomial time in which the empirical Bayes denoiser is reached ([[latourellevigeant2026generalization]]). This is the only approach on the page that proves a statement about the score that training reaches and the generated distribution together, and its reach is the lazy regime. The calculation of [[urfin2026first]] is in the same regime, with a finite number of frozen noises in place of the average. It extends to sample sizes of a higher power of the dimension, and it ties the later time to a group of small eigenvalues that can be damped. The empirical counterpart is that memorization rises with training time at a fixed sample size ([[gu2025memorization]]).

**Capacity and the comparison of training losses.** The laboratory of [[buchanan2025edge]] compares the training loss of a partially memorizing denoiser with that of a generalizing one and predicts the model size at which the comparison reverses, which is where the transition is observed in its experiments ([[buchanan2025edge]]). Its appeal is that it reduces the question to two losses on the training sample, and its limit is that both denoisers are Gaussian mixtures and the comparison is an asymptotic approximation; the hypothesis itself is stated for any trained denoiser and is not proved.

**The inductive bias of the architecture.** [[kadkhodaie2024generalization]] measures trained denoisers directly and finds that the eigenvectors of their Jacobian form a geometry-adaptive harmonic basis, in which images are sparse, and that two models trained on disjoint subsets of a large set converge to nearly the same function and generate nearly identical samples. This approach reports what a trained image model represents, and it is empirical: the source gives no theorem that a trained denoiser converges to such a basis, and no law for the sample size at which the agreement appears.

**The order in which statistics are learned.** Low-order statistics are learned first: the covariance by one neuron in a theorem, the mean and the covariance by U-Nets in experiments ([[bardone2026theory]]; [[wang2026random]]). Two large samples of one distribution share these statistics, so this accounts for part of the agreement between networks trained on disjoint sets: [[wang2026random]] trains on sets chosen to differ in their mean or variance, and the networks then agree much less (Section 3). The order says what comes early. It does not say why a network that is trained for long should not copy, and a network that knew only the covariance would generate Gaussian samples.

**The information that a denoiser uses.** If each pixel is estimated from a restricted view of the noisy image, copying is ruled out above a boundary in the sample size, and for patches the boundary can be located on image data ([[hunt2026exact]]). The appeal is that the result needs no assumption on training. Its limit is the same: a network is not told to use patches, it agrees with the patch denoiser best early in training and less later, and the source says that the theory cannot capture biases that come from the learning dynamics (Section 6).

**The size of the training set.** Memorization falls as the training set grows, in the experiments of [[gu2025memorization]], of [[kadkhodaie2024generalization]] and of [[wang2026random]], and the transition size depends on the architecture, the image size and the distribution. This is a regularity to be explained, not a mechanism: none of the three states a law for the transition size, and the kernel theory's proportional regime turns the sample size into a ratio with the dimension rather than a separate axis ([[latourellevigeant2026generalization]]). The laws on this page are for simple denoisers: a delay that grows like $n/d$ for a kernel ([[urfin2026first]]), and a boundary at which $\log n$ equals the information in the observation for a restricted Bayesian denoiser ([[hunt2026exact]]).
