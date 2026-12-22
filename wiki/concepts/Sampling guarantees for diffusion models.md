---
type: concept
summary: "What an accurate score implies for the sample: the diffusion sampler outputs a distribution whose distance from the data is set by its score error and its step size."
home: "[[Architectures]]"
prerequisites: ["[[Diffusion models]]", "[[Score matching]]"]
frameworks: []
models: []
architectures: ["[[Diffusion models]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> If the score of the data is accurate in $L^2$, the diffusion sampler outputs a distribution within a total variation distance of the data that is set by its score error and its step size, with a number of steps polynomial in the dimension and in the accuracy, under a Lipschitz score, a finite second moment and a finite KL divergence to the Gaussian.

> [!notation]
> - $q$ — the data distribution: the distribution that the sampler is meant to draw a sample from.
> - $\varepsilon$ — the target accuracy on the total variation distance.
> - $s$ — the order of the Hölder smoothness of the density on the cube, greater than two. The integer order of the derivatives that the Hölder norm bounds is one below the ceiling of $s$.

**Sampling guarantees for diffusion models** is the part of the theory of [[Diffusion models]] that asks what an accurate score implies for the sample. The sampler has three sources of error: the score estimate, the discretization of the reverse process, and the replacement of the noised data distribution at the final time by the standard Gaussian. [[The total variation distance of the diffusion sampler is bounded by its score error]] bounds the output by one term for each of them, and the source draws the consequence that, given an $L^2$-accurate score estimate, a sampler of this kind can sample from essentially any data distribution ([[chen2023sampling]], Section 1.1). The bound of [[gao2026local]] completes the reduction for two classes of targets: it proves that the empirical denoising minimizer attains an $L^2$ score error that the reduction turns into a sampling rate, and that the exponent of that rate matches a minimax lower bound over each class when the tail and bias bounds are large enough (sub-Gaussian class) or when the cube class contains a Hölder neighborhood of the uniform density (cube class).

The question is worth separating from the other half of the theory. Whether the score of a high-dimensional distribution can be learned at all is the subject of [[Score matching]], and the bound above does not answer it: it takes the error of the score estimate as given, and the other two sources of error are controlled by the step size and by the final time. That is the sense in which the sampling problem reduces to the estimation problem, which the source calls a black-box reduction of sampling to learning the score ([[chen2023sampling]], Section 1.1). [[gao2026local]] closes the reduction for two classes of targets: the estimator and the sampling rate of [[The diffusion sampler recovers a sub-Gaussian target at the minimax total variation rate]] and of [[The diffusion sampler recovers a cube density at the minimax total variation rate]] bound the error of the score estimate from the finite sample, and the reduction turns it into the rate of the sample.

## Intuition

The reverse process is a diffusion whose drift contains the score, and the sampler is the same diffusion with the score replaced by an estimate $s_\tau$ and with the drift frozen within each step. The path measures of two diffusions driven by the same noise have a KL divergence that is an expected integral of the squared difference of their drifts, by Girsanov's theorem; this is what the proof computes, in Eq. (5.7) and Eq. (5.8) of the source ([[chen2023sampling]], Section 5.1). An error of the score that is small in $L^2$ is therefore an error of the path measures that is small in KL divergence, and Pinsker's inequality turns the one into a total variation distance between the samples.

The remaining two errors enter through the same quantity. Within a step the drift is frozen at the value it has at the start of the step, so the score that the step uses differs from the true score by the change of the score along the process, which the Lipschitz condition bounds by the size of the step and by the movement of the process in that time. And the sampler starts from the standard Gaussian rather than from the data noised for the final time; that choice costs the term $\sqrt{\operatorname{KL}(q \,\Vert\, \mathcal{N}(0, I_d))}\,\mathrm{e}^{-T}$, because the forward process converges to the Gaussian exponentially fast. The three terms of the bound are these three errors: the choice of the step size controls the discretization, the choice of the final time controls the initialization, and what remains is the error of the score estimate, which the sampler does not choose ([[chen2023sampling]], Section 3.1).

> [!intuition] Why an $L^2$ error is the right one
> The denoising objective of a diffusion model is an $L^2$ loss, so an $L^2$ bound on the score error is the bound that training can give. An $L^\infty$ bound would control the estimate everywhere, including where the density is very small and where no training sample is seen, and the source says that such a bound is not to be expected in practice ([[chen2023sampling]], Section 1).

## The smallest model that shows it

Take the data distribution to be the standard Gaussian, $q = \mathcal{N}(0, I_d)$. Then the forward process leaves it unchanged at every time, so the score is exactly the function $x \mapsto -x$ at every time, and the sampler can use it with no error at all: $\varepsilon_{\mathrm{score}} = 0$. The three conditions of [[The total variation distance of the diffusion sampler is bounded by its score error]] hold with this data: the score is $1$-Lipschitz, so $\Lambda = 1$, the second moment is $d$, and the KL divergence from the standard Gaussian is zero.

The bound then has one term left, the discretization, and putting these values into it gives

$$\operatorname{TV}(\hat q_T, q) \lesssim \bigl(\sqrt{dh} + \sqrt{d}\,h\bigr)\sqrt{T} .$$

The initialization term vanishes for any final time, and the score error vanishes, so what the sampler loses is the cost of freezing the drift within a step. A step size of the order of $\varepsilon^2/d$, with a final time of order one, brings the distance to $\varepsilon$ after a number of steps of the order of $d/\varepsilon^2$; the source's general choice of the step size is of the same form ([[chen2023sampling]], Section 3.1). In this model the sampler's error is a discretization error and nothing else.

## Formal statement

The first statement is the guarantee in total variation. It is for a data distribution whose score is Lipschitz at every time, which the source notes entails that the data distribution has a density with respect to Lebesgue measure; it holds at every dimension, without an asymptotic regime ([[chen2023sampling]], Sections 1.1 and 3.1).

![[The total variation distance of the diffusion sampler is bounded by its score error]]

The bound is not a statement about a trained network. The score estimate is an arbitrary function whose error is measured under the noised data distribution, and the theorem says that the sampler is accurate to the extent that this error is. The iteration count has the dimension over the squared accuracy, with the squared Lipschitz constant as a factor, which the source compares with the count of Langevin Monte Carlo under a log-Sobolev inequality and calls evidence that its dependence on the dimension and on the accuracy is of the right order ([[chen2023sampling]], Section 3.1).

## Learning the score

The source of the bound above takes the accuracy of the score estimate as given. [[gao2026local]] supplies it for two classes of targets, by way of the denoising objective: the conditional noise mean of the denoiser is locally analytic with explicit radii ([[The conditional noise mean is locally analytic in the observation and the noise scale]]), which gives a deep ReLU network that approximates it to any tolerance ([[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]]), and the global empirical minimizer of the denoising risk over that class has an estimation error that the same reduction turns into a sampling rate. The first statement then applies with the learned score in place of an arbitrary one, and the rate of the sample follows.

![[The diffusion sampler recovers a sub-Gaussian target at the minimax total variation rate]]

This is what the page's first statement leaves open, made explicit for a class: over every target with a sub-Gaussian tail and a Gaussian smoothing bias of order $\beta$, the sampler built on the empirical denoising minimizer recovers the target at the expected total variation rate $n^{-\beta/(2\beta+d)}$ up to logarithmic factors, with a network of at most $n^{d/(2\beta+d)}$ nonzero parameters up to logarithmic factors, and the exponent is minimax over the class when the tail and bias bounds are large enough. The statement is an existence statement about the global empirical minimizer: it says nothing about what an optimizer finds.

![[The diffusion sampler recovers a cube density at the minimax total variation rate]]

The cube statement is the same reduction over targets whose density is supported on the unit cube, bounded away from zero there and Hölder smooth of order $s > 2$ up to the boundary: the rate is $n^{-s/(2s+d)}$ up to logarithmic factors, the classical minimax exponent for this kind of error on a bounded domain. Smoothness on the support improves the rate despite the first-order boundary bias that the cube incurs, because the bias term is dominated by the statistical term at the stopping scale of the construction.

The second statement drops the Lipschitz condition and the finite divergence from the Gaussian, and keeps only that the data are supported in a ball. It pays for this in the metric: the conclusion is in the Wasserstein distance of order two, and it is reached by stopping the sampler early and projecting its output onto a ball ([[chen2023sampling]], Section 3.2).

![[Early stopping gives a Wasserstein guarantee for compactly supported data]]

The stopping time is the one at which the forward process has smoothed the data by the target accuracy, and the projection is what makes the two distributions comparable in the Wasserstein distance at the scale of the ball. The number of steps is of order $d^3 R^8 (R \vee \sqrt{d})^4 / \varepsilon^{12}$ up to logarithmic factors: polynomial, and of a much higher degree than the count of the total variation bound ([[chen2023sampling]], Section 3.2).

## Evidence and limits

Both statements are proved, and neither is accompanied by an experiment: the sources are papers of theory, and they report no measurement of a trained sampler. What the first establishes is a statement of the form "if the score error is this small, then the sample is this close": the sampler's error is controlled by the error of the score estimate. The two statements of [[gao2026local]] are proved too, and they close the loop for their classes: the error of the score estimate is bounded for the global empirical denoising minimizer, and the reduction turns it into the rate of the sample.

The gap between this and an end-to-end guarantee is the estimation of the score. The source states it as its main limitation: the training of the score network is a non-convex problem, and it says that a resolution of that problem, even for simple learning tasks, together with its own result, would give the first end-to-end guarantees for these models ([[chen2023sampling]], Section 7). [[gao2026local]] bounds the error of the global empirical minimizer over a specified deep ReLU class for its two classes of targets; it says nothing about what gradient descent finds, and whether the rate $n^{-s/(2s+d)}$ is achieved by the empirical minimizer for sub-Gaussian $s$-Hölder densities on the whole space when $s>2$ is left open by the source (Section 8).

The Lipschitz condition excludes the case the [[manifold hypothesis]] describes. When the data are supported on a lower-dimensional set, the score of the data distribution is not defined at time zero, so the total variation bound, which asks for a Lipschitz score at every time, does not apply, and both papers analyse the sampler only after a short time of noising: in this page's results by early stopping, and in the Wasserstein bound of [[debortoli2022convergence]] by truncating the backward process. The source of the total variation bound says that a non-trivial total variation guarantee is not possible in that setting, because the sampler's output has full support and the total variation distance is then one, as De Bortoli (2022) pointed out, and its KL term is infinite when the data are not absolutely continuous with respect to the Gaussian ([[chen2023sampling]], Section 3.2); [[debortoli2022convergence]] says the same of its own setting, that total variation and KL bounds are vacuous when the two densities are not supported on the same set, which is why it works in the Wasserstein distance of order one instead. [[debortoli2022convergence]] proves a quantitative bound in the Wasserstein distance of order one under compact support, with a score error of a pointwise form that is allowed to blow up at time zero ([[debortoli2022convergence]], Theorem 1); the source of the total variation bound compares its own Wasserstein bound with that one and says that it vastly improves on the exponential dependencies there ([[chen2023sampling]], Section 3.2).

The total variation bound comes with no lower bound on the number of steps that a sampler of this kind needs. The comparison with Langevin Monte Carlo is offered as evidence for the order of the iteration count, not as a proof that no better count is possible ([[chen2023sampling]], Section 3.1). And the number of steps is polynomial but of high degree in the dimension and in the accuracy: the twelfth power of the accuracy in [[Early stopping gives a Wasserstein guarantee for compactly supported data]], against the tenth in the bounded-Lipschitz bound of the source's Corollary 4.

## Relation to other ideas

The estimation half of the question is [[Score matching]], which is the objective that produces the score estimate, and its $L^2$ error is exactly the quantity that the guarantee is stated in. The training of the score network is the gap the source leaves, and the subject [[gao2026local]] attacks: it says that a resolution of the estimation problem, together with its own result, would give the first end-to-end guarantee for these models ([[chen2023sampling]], Section 7), and [[gao2026local]] supplies an estimator and a rate for the classes of its assumptions.

The statements here say nothing about which score a trained network learns. That question is the subject of [[Generalization and memorization in diffusion models]], where the optimum of the objective with a finite sample reproduces the training set: the guarantee of this page is about the sampler given a score, and it applies to any score estimate that meets its $L^2$ bound. Training does not reach all parts of the score at once: [[A single-neuron denoiser learns a covariance spike long before an independent cumulant spike|for a denoiser with one neuron]] the part of the score that depends on the covariance is learned long before the part that depends only on higher statistics ([[bardone2026theory]]).

The proof is an argument in stochastic calculus, over the path measures of two diffusions, and the tools it uses are those of [[Stochastic calculus basics]]: Girsanov's theorem and Pinsker's inequality. The forward process itself is the Ornstein–Uhlenbeck process, and the architecture that the statements are about is [[Diffusion models]].