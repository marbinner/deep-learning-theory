---
type: concept
summary: Curvature-based methods and what limits them at scale.
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]", "[[Second-order and natural gradient methods]]", "[[Adaptive gradient methods]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Second-order methods rescale the gradient by a matrix that measures curvature, and the exact ones do not pay on a deep network: the Hessian is too large to form and indefinite away from a minimum. What works at scale keeps part of the curvature — a Kronecker product of small factors, a diagonal estimate refreshed every few steps, a matrix per tensor axis — and what the best measurements show is a two-fold reduction of the steps to reach a validation loss in language-model pre-training ([[liu2024sophia]]), bought with a clip on each update that caps the worst case when the curvature estimate is wrong.

**Second-order optimization in deep learning** is the practice of training a network with an update that uses curvature: the Hessian of the training objective, the Fisher information matrix of the model, or an estimate of one of them. It sits in the [[Optimization]] hub beside the first-order optimizers such as [[Gradient descent]] and [[Stochastic gradient descent (definition)|stochastic gradient descent]], and the exact methods and the reason they do not scale are on [[Second-order and natural gradient methods]], which this page builds on rather than repeats. What this page covers is the other half of the story: which approximations of the curvature have been measured to pay off on a deep network, what one of them is proved to buy in a simplified setting, and what limits the whole class at the scale where language models are trained. The opening claim is about those measurements and that theorem, and about nothing more: the class has no guarantee that it accelerates training of a general deep network, and the section on evidence and limits below says where each claim stops.

## Intuition

A gradient step treats every direction in parameter space the same, however differently the loss curves in each. On a loss that is steep in one direction and flat in another, one step size is either too large across the steep direction, where it makes the iterate oscillate, or too small along the flat one, where it makes slow progress. The curvature of the loss in a direction is the eigenvalue of the Hessian $H = \nabla_\theta^2 \mathcal{L}$ along it, and [[Hessian spectrum|the Hessian of a trained network]] is far from isotropic: a dense bulk of eigenvalues near zero with a few large outliers, the largest of which is the [[Sharpness|sharpness]]. The measurements of [[liu2024sophia]] see the same anisotropy in the diagonal of the Hessian: on a 125M-parameter GPT-2, the distribution of the positive diagonal entries of the Hessian is dispersed (Section 2.1, Figure 3). A second-order step rescales each direction by its curvature: the [[Newton's method|Newton step]] divides the gradient by the Hessian, and [[Preconditioned stochastic gradient descent|preconditioned stochastic gradient descent]] divides it by any positive-definite matrix in place of the scalar learning rate. The ideal is exact on a quadratic: [[Newton's method reaches the minimizer of a positive-definite quadratic in one step]] says one Newton step lands on the minimizer of a strongly convex quadratic from anywhere.

Three things stand in the way of the exact step on a network, and each shapes the approximations below. The Hessian has one entry per pair of the $p$ parameters, so it cannot be formed, stored or inverted when $p$ is in the millions — the source says the more sophisticated second-order optimizers often incur too much per-step overhead (Abstract). Away from a minimum it has negative eigenvalues, so the Newton step need not point downhill at all: the source's own account is that vanilla Newton's method could converge to a maximum when the local curvature is negative, and its illustration shows it converging to a saddle point ([[Critical points and saddle points|saddles]]; [[liu2024sophia]], Section 2.1). And the curvature changes along the trajectory, so an estimate from one batch is stale at the next. What the practical methods do is keep as much of the curvature as the budget allows — a diagonal, a block-diagonal, a Kronecker product of two smaller matrices, one matrix per axis of each weight tensor — and add a safeguard for the directions the kept part misjudges.

> [!example]
> The source of the Sophia result shows the difference with a two-dimensional loss, one part sharp and one flat ([[liu2024sophia]], Section 2.1): a scalar learning rate is capped by the sharp part and creeps along the flat one; the sign step, which is what Adam reduces to without its averages, moves every coordinate by the same size and bounces in the sharp one while barely lowering the loss of the flat one; the clipped Hessian step makes fast progress in the flat dimension without oscillating in the sharp one. This is an illustration in the source, not a theorem, and it is the picture the measurements of the evidence section below are run against.

The empirical shape of what works at scale is on [[Adaptive gradient methods]]: Adam and its relatives rescale each coordinate by the gradient's own statistics, and they dominate the training of transformers ([[liu2024sophia]], Section 5). The source says the benefit of that first-order preconditioner is not yet well understood (Section 1); [[kunstner2019limitations]] reads the empirical Fisher, the EMA of squared gradients that Adam's denominator estimates, as adapting to gradient noise rather than to curvature, and [[bernstein2024old]] reads Adam's update without its averages as sign descent, the steepest descent step in the infinity norm. The second-order methods of this page take the further step of measuring curvature directly, and the question they answer is whether that measurement pays for itself.

## The smallest model that shows it

The smallest model in which a second-order step is proved to buy something is the strongly convex quadratic, where the exact Newton step finishes in one step, [[Newton's method reaches the minimizer of a positive-definite quadratic in one step]]:

![[Newton's method reaches the minimizer of a positive-definite quadratic in one step]]

The smallest model in which a *stochastic, clipped* second-order step is proved to buy something is the deterministic, full-Hessian version of Sophia analyzed in [[liu2024sophia]]. Its update rotates the Newton step into the eigenbasis of the Hessian at the current parameters, clips each coordinate there, and rotates back:

![[Deterministic Sophia reaches an accuracy epsilon in a runtime bound free of the condition number]]

What the theorem adds to the one-step result is the removal of a dependence, not a new conclusion about quadratics: the loss of a non-quadratic objective that is strictly convex and whose Hessian does not change by more than a factor of two within a ball still falls to any given accuracy, in a number of steps that has no condition number in it, where the usual analysis of gradient descent carries the largest curvature and the usual rate of simplified Adam carries the condition number itself ([[liu2024sophia]], Section 4). The clip is, in the source's own account, what safeguards the update against the Hessian being inaccurate, changing rapidly, or negative — where the Hessian entry is negative or mistakenly estimated as such, the clipped step defaults to stochastic momentum SignSGD — and what allows the Hessian to be estimated infrequently and stochastically ([[liu2024sophia]], Sections 2.2 and 2.3).

## Formal statement

The exact second-order iteration and the first approximations that fit a network are defined on [[Second-order and natural gradient methods]]; the part of it this page's statements rest on is the preconditioned form and the curvature the diagonal methods estimate. The statement notes of this page are:

The runtime bound of the clipped full-Hessian step, under the two assumptions of the source's analysis:

![[Deterministic Sophia reaches an accuracy epsilon in a runtime bound free of the condition number]]

Both assumptions are conditions on the objective alone, and neither is claimed for a trained network:

![[The training objective is strictly convex with a unique minimizer]]

![[The Hessian changes by at most a factor of two within a ball]]

And the measurement that motivates the class at scale — the one the opening claim refers to:

![[Sophia halves the steps to reach a validation loss in GPT pre-training]]

The algorithm the measurement is about is [[Sophia]], which preconditions the moving average of the gradient by a moving average of a diagonal Hessian estimate, updated every few steps, and clips each coordinate of the update; its two diagonal estimators, a Hutchinson estimator from a Hessian-vector product and a Gauss-Newton-Bartlett estimator from resampled labels, are in the remarks of that note.

## Evidence and limits

The measurement behind the opening claim is the pre-training of GPT-2 models of 125M, 355M and 770M parameters on OpenWebText and of GPT-NeoX models of 1.5B and 6.6B parameters on the Pile: Sophia reached the validation loss of a tuned AdamW with half the steps, total compute and wall-clock time, which is the source's criterion for a 2x speed-up; in the 100K-step runs the gap between Sophia and AdamW grew with the model size ([[liu2024sophia]], Sections 3.1 to 3.3; the note above has the setup and the limits). The source says twice that no earlier report showed a second-order optimizer achieving a speed-up of this kind: in Section 2.2, "to the best of our knowledge, there has not been previous reports that showed second-order optimizers achieve a speed-up on decoder-only large language models in wall-clock time or total compute", and in Section 5, "to the best of our knowledge, there was no previous report that second-order optimizers can achieve a speed-up on large language models in total compute". It attributes the failure of earlier second-order methods to the computational and memory overhead of frequent Hessian computation, which its authors suspect hindered wall-clock improvements, and, for some methods, to a dependence on the architecture or the hardware ([[liu2024sophia]], Section 5).

The limits of each claim, stated where the notes keep them:

- The theorem is about the deterministic iteration with the full Hessian as preconditioner and clipping in the eigenbasis of the Hessian. The source says it uses the full Hessian because a diagonal preconditioner cannot always work for general functions; the trained algorithm, with its diagonal estimate updated every ten steps, is not covered by the bound ([[liu2024sophia]], Section 4).
- The measurement covers five model sizes on two corpora, at a fixed batch size, learning-rate schedule and initialization. The source did not compare above 6.6B parameters for lack of resources, and evaluated downstream tasks on only four SuperGLUE subtasks, which it says is partly due to the limited model size ([[liu2024sophia]], Appendix C).
- The earlier evidence on this page's subject is K-FAC on deep autoencoders, which the page [[Second-order and natural gradient methods]] reports: with its momentum technique, a per-iteration rate of progress orders of magnitude higher than the calibrated SGD-with-momentum baseline on the three deep-autoencoder problems, and without that technique it was not significantly faster than the baseline; the runs use an exponentially increasing mini-batch, and the paper's only classification result is a demonstration on a down-scaled MNIST, not a benchmark comparison ([[martens2015optimizing]], Section 13 and Figure 2).
- The curvature the diagonal methods estimate is not the curvature the Newton step would use: the Gauss-Newton-Bartlett estimator is unbiased for the diagonal of the Gauss-Newton matrix and biased for the diagonal of the Hessian ([[liu2024sophia]], Section 2.3), and the source uses the full Hessian in its analysis because a diagonal pre-conditioner cannot always work for general functions (Section 4). [[kunstner2019limitations]] studies when a similar substitute, the empirical Fisher, stands in for the Fisher.

What the sources read for this page say about the guarantee is narrow on both sides: the source's proved statement is about a deterministic convex iteration (Section 4), and its measured statement is about five language models (Section 3.3). Neither states a guarantee that a second-order method accelerates the training of a general deep network, and neither states the absence of one. Whether the speed-up survives scale, architecture and domain is recorded in the source's own limitations (Appendix C) and left open here.

## Relation to other ideas

- [[Second-order and natural gradient methods]] is the page for the exact methods, the Fisher and K-FAC; this page is what the curvature approximations have been measured to buy at scale and what one of them is proved to buy in a simplified setting.
- [[Adaptive gradient methods]] rescales each coordinate by the gradient's own statistics. Sophia's motivation is that this is not enough adaptation: without its averages Adam's update is a sign step, whose size is the same in every coordinate, so flat directions make slow progress ([[liu2024sophia]], Section 2.1). [[bernstein2024old]] reads that sign step as steepest descent under the infinity norm; [[Steepest descent under a norm]] is the page where that reading and the norms of the other first-order optimizers are collected.
- [[Preconditioned stochastic gradient descent]] is the general form of every update on this page: a positive-definite matrix in place of the scalar learning rate. [[Newton's method]] and [[Natural gradient descent]] are its exact members.
- [[K-FAC]] and [[Sophia]] are two of the approximations: the first factors each layer's block of the Fisher into a Kronecker product, the second keeps a diagonal estimate refreshed every few steps; [[Shampoo]] keeps one matrix per axis of each weight tensor, and [[SOAP]] runs Adam in Shampoo's eigenbasis ([[vyas2024soap]]).
- [[Gradient clipping]] caps the size of a gradient step; Sophia's per-coordinate clip caps the size of each coordinate of a preconditioned step, which the source presents as what lets the diagonal estimate be updated rarely and still be safe ([[liu2024sophia]], Sections 2.2 and 5).
- [[Hessian spectrum]] and [[Sharpness]] describe the curvature these methods respond to; the stability threshold $2/\eta$ of [[Edge of stability]] is the constraint a scalar step size faces ([[cohen2021gradient]]), and the claim of the runtime bound is that a clipped curvature step evades it in the convex setting.
- [[Critical points and saddle points]] is why the exact Hessian is unsafe away from a minimum, and the source's illustration of Newton's method converging to a saddle point is part of its motivation for clipping ([[liu2024sophia]], Section 2.1).
- [[Convergence of Adam]] and [[Why adaptive methods beat SGD on transformers]] record what is proved and what is open about the first-order methods that second-order methods are measured against.
