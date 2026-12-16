---
type: open-problem
summary: "For which targets can a learned feature vector be replaced by a Gaussian with matching first two moments without changing the limiting test risk?"
home: "[[Open problems]]"
prerequisites: ["[[Gaussian equivalence]]", "[[Two-layer network]]", "[[Feature learning after one gradient step]]"]
status: open
review: draft
---

> [!open]
> For which targets, under which training rule and scaling of samples, input dimension, width and number of gradient steps, can the feature vector after feature learning be replaced by a Gaussian with matching first two moments without changing the limiting test risk?

## The question

Before training, the first layer of a two-layer network is fixed at random, and the [[Gaussian equivalence|Gaussian equivalence property]] says that the training and test errors of ridge regression on its nonlinear random features agree in the proportional limit with those of a [[Gaussian surrogate model|Gaussian surrogate]] that matches the first two moments of the features. Once the first layer moves, its weights depend on the labels and the coordinates of the feature vector are no longer conditionally independent given the inputs, so the comparison is no longer between a fixed kernel and its surrogate. The question on this page asks what replaces that comparison after feature learning: for which targets, and under which joint scaling of sample size, dimension, width, learning rate and number of first-layer steps, does the population risk of a readout fitted on the trained features equal the risk of a Gaussian model with the same mean and covariance, and when must the Gaussian model be conditional on a learned direction or fail altogether. [[ba2022highdimensional]] proves the equivalence for a fixed number of small first-layer steps, while [[dandi2023how]] and [[moniri2023theory]] show that a large first-layer step changes the picture.

The first precise statement concerns the error floor after the first layer has learned only part of the target. [[dandi2023how]] conjecture that when the width and sample size grow as powers of the dimension and the first layer learns only a subspace of the target's directions, the limiting test error cannot go below the squared norm of the target component that is non-polynomial of the relevant degree in the orthogonal directions. The conjecture is open in general beyond the proportional regime; its bounded-width case is proved as Proposition 8 of [[dandi2023how]] and its proportional case as Corollary 11 of the same paper.

![[Conjecture on the limiting test error after learning a subspace of a multi-index target]]

The second conjecture concerns the small-step regime and the spectrum of the [[Gaussian equivalence|Gaussian equivalent]] trained feature model rather than the risk alone. [[ba2022highdimensional]] conjecture that after one first-layer gradient step of learning rate of order one, the singular values of the trained feature matrix and the squared overlap of its top left singular vector with new labels agree with those of the Gaussian equivalent model. This is the spectral counterpart of [[Gaussian equivalence of the test risk after a fixed number of first-layer gradient steps]].

![[Conjecture on the spectrum and label alignment of the conjugate kernel after a small gradient step]]

The spike eigenvalue and its alignment with the test labels are proved under narrower single-index and Gaussian assumptions by [[wang2024nonlinear]].

![[The conjugate kernel after fixed first-layer gradient steps has a spike with the predicted eigenvalue and label alignment]]

## What is known

The positive baseline is the untrained random features model, for which Gaussian equivalence is a theorem in the proportional limit; the [[Gaussian equivalence|framework page]] records its assumptions and the statement [[Gaussian equivalence of the training error of random features]]. [[ba2022highdimensional]] extend the comparison to a first layer trained for a fixed number of full-batch gradient steps at learning rate of order one, with an odd smooth centered activation and a single-index teacher. Their theorem below shows that the trained feature map remains Gaussian equivalent to its surrogate, in the sense that the two limiting population risks agree in probability.

![[Gaussian equivalence of the test risk after a fixed number of first-layer gradient steps]]

The spectral conjecture above is supported in a narrower setting by the spike calculation of [[wang2024nonlinear]]: after a fixed number of first-layer gradient steps with fixed learning rates, under a single-index teacher with isotropic Gaussian covariates and Gaussian label noise and a normalized smooth activation and link, the conjugate kernel has a spike at the predicted location and its leading eigenvector has the predicted positive overlap with the test labels when $\theta_1 > \gamma_0^{1/4}$ and $z'(-1/\lambda_1) > 0$.

> [!notation]
> - $z$ — the first auxiliary function defined by Eq. (2.7) of [[wang2024nonlinear]] for the limiting width-to-sample ratio and the measure of Theorem 5, as in [[The conjugate kernel after fixed first-layer gradient steps has a spike with the predicted eigenvalue and label alignment]]; not the pre-activation of a network or a test input.

The Gaussian equivalent model of the theorem can only read off the linear part of the target. [[ba2022highdimensional]] prove the following lower bound, which is the precise sense in which the small-step trained kernel stays in the linear regime even though its risk improves over the untrained random features model.

![[A Gaussian equivalent model cannot learn the nonlinear part of a single-index target]]

The ceiling of the small-step theorem can be crossed by taking a larger first-layer step. [[ba2022highdimensional]] show that after one gradient step of size of order the square root of the width, a Gaussian integral $\tau^\star$ controls an upper bound on the risk of ridge regression on the trained features, and when the activation and teacher link match, that bound can lie below the squared norm of the nonlinear part of the teacher.

![[One large first-layer gradient step bounds the test risk by the constructed student risk plus kernel terms]]

The separation is proved explicitly for the error function and hyperbolic tangent pairs, and it is the evidence of [[ba2022highdimensional]] that the small-step Gaussian equivalence property does not extend to a large step even for a single-index target.

![[One large first-layer gradient step learns nonlinear components for erf and tanh teachers]]

For one giant step in the proportional regime with a multi-index Gaussian target, [[dandi2023how]] replace the unconditional Gaussian surrogate by a conditional one: condition on the projection of the input on the learned direction, and match the conditional mean and covariance of the trained features and their correlation with the orthogonal input component. The definition below makes that conditional surrogate precise.

![[Conditional Gaussian equivalence]]

Under a bounded minimizer assumption on the second-layer ridge estimator and nonzero first Hermite coefficients of both the student activation and the target, [[dandi2023how]] prove that the training and generalization errors of the trained features agree with those of the conditional Gaussian features. The main text states the result informally and Appendix C.2 gives the full statement with its bounded-minimizer hypothesis.

![[Conditional Gaussian equivalence after one giant first-layer gradient step]]

A consequence is that, in the proportional regime with one giant step, only the linear part of the target in the directions orthogonal to the learned direction can be learned, which is the case of the conjectured lower bound of [[dandi2023how]] with both exponents equal to one.

![[Only the linear component along the learned direction is learned after one giant step]]

For a first-layer step whose size grows as a power of the sample size, [[moniri2023theory]] take a different route. Instead of replacing the trained features by a Gaussian vector, they prove that the trained feature matrix can be replaced, without changing the limiting training and test errors, by the untrained feature matrix plus one spike per polynomial degree. Gaussian equivalence is then applied only to the untrained part.

![[Trained features after one gradient step can be replaced by their spike approximation without changing the test error]]

[[moniri2023theory]] explicitly notes that the ordinary Gaussian equivalence property fails when the weight matrix is updated with a large gradient step, which is why the equivalence theorem is about the spike approximation and not about a Gaussian replacement of the trained features.

## What a solution would have to show

The known results leave several gaps that a proof would have to close. [[ba2022highdimensional]] require the number of first-layer steps to stay fixed and the learning rate to be of order one, and report that the equivalence can fail when the first layer is trained longer; their spectral conjecture [[Conjecture on the spectrum and label alignment of the conjugate kernel after a small gradient step]] remains open in general even in that regime, although [[wang2024nonlinear]] prove its spike-eigenvalue and label-alignment part under narrower single-index, Gaussian-covariate and Gaussian-label-noise assumptions. [[dandi2023how]] require the proportional scaling with both exponents equal to one, assume the second-layer minimizer is bounded in the sup norm, and prove a conditional rather than unconditional equivalence for a single learned direction; their general conjecture for polynomial scalings remains open beyond the bounded-width case proved as Proposition 8 and the proportional case with exponents equal to one proved as Corollary 11. [[moniri2023theory]] prove an equivalence to the spike approximation for step sizes in the windows $\frac{\ell-1}{2\ell} < \alpha < \frac{\ell}{2\ell+2}$ and apply Gaussian equivalence only to the untrained features, leaving the case of a boundary exponent and the case where both stages use the same data open ([[moniri2023theory]]).

The general lower bound is the conjectured statement of [[dandi2023how]], with the bounded-width case proved as its Proposition 8 and the proportional case as its Corollary 11.

## Approaches tried

The first approach perturbs the random feature kernel by a small first-layer step. [[ba2022highdimensional]] analyze a fixed number of full-batch gradient steps of size of order one, using the orthogonal decomposition of the target into its constant, linear and higher-degree parts (3.4) and the fact that the displacement of the weights remains small; they obtain the exact Gaussian equivalence of that regime (their Theorem 5) and show that the Gaussian equivalent model cannot learn the nonlinear target component (their Fact 6). They also show empirically that the agreement with the Gaussian equivalent prediction persists for several tens of steps with a small learning rate but can fail when training continues longer (Section 4.1 and Appendix A.1).

The second approach uses one giant step and a conditional central limit theorem. [[dandi2023how]] decompose the trained weight matrix into a spike plus a bulk and replace the standard one-dimensional central limit theorem by a conditional version given the projection on the learned direction; this yields the conditional Gaussian equivalence theorem and its consequence that only the linear part along the learned direction is learned in the subspace orthogonal to it. The approach stops at one learned direction, the proportional scaling $n,m = \Theta(d)$, and an assumption on the second-layer minimizer; their numerical experiments in Figure 3 illustrate both the improvement when a linearly connected direction exists and its absence when the nonlinear component is orthogonal to the learned direction.

The third approach keeps only the untrained part Gaussian and treats the learned part as spikes. [[moniri2023theory]] show that one gradient step of size $n^{\alpha}$ adds one spike per polynomial degree to the feature matrix and prove that replacing the trained features by the untrained ones plus these spikes does not change the limiting training or test errors; Gaussian equivalence is then applied to the untrained features alone. The source notes that the ordinary Gaussian equivalence property fails for a large step, and its numerical experiments in Figures 2 and 3 show the spikes and the resulting decrease in test error when the target has the matching nonlinear component.

A fourth direction is the conditional Gaussian model itself: [[dandi2023how]] prove that a particular conditional Gaussian surrogate, matching conditional moments given the learned direction, gives the same limiting training and generalization errors after one giant step in the proportional regime (the definition above).
