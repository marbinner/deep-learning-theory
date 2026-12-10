---
type: concept
summary: "The structure of minibatch gradient noise: its scale, its covariance and its dependence on the loss."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Noise scale of stochastic gradient descent]]"]
frameworks: ["[[Stochastic differential equation approximations of SGD]]"]
models: []
explains: []
status: contested
review: draft
---

> [!claim]
> The minibatch gradient of stochastic gradient descent is a noisy estimate of the full gradient, and three things describe that noise: its scale, the noise scale; its covariance, which the sources that model it take to be proportional to the Hessian; and its shape, which one line of measurements says is heavy-tailed rather than Gaussian. The scale is measured and predicts the critical batch size to the order of magnitude; the covariance is an assumption with a derivation in one model ([[kunin2024limiting]], Appendix B) and a measured alignment between the two matrices in another ([[Top-Hessian subspace holds almost all of the gradient at a trained point]]); the shape is disputed, and the two answers give different dynamics.

**SGD noise** is the difference between the gradient on a random minibatch and the gradient on the whole training sample. It is what makes [[Stochastic gradient descent (definition)|stochastic gradient descent]] different from [[Gradient descent (definition)|gradient descent]] as a dynamical system: the full-batch iteration settles at a minimum, while the noisy one keeps moving around it, and where it moves and how far depends on the structure of that noise. This page is about the structure itself — its scale, its covariance and its shape — and not about what the noise does to the solution training selects, which is the subject of [[Implicit regularization of SGD]]; the two pages meet at the noise scale, which the regularization theory keeps as the single number that summarizes the noise. The structure is known in three parts of different strength. The scale is measured and predicts the critical batch size to the order of magnitude. The covariance is assumed proportional to the Hessian, with a derivation in one model ([[kunin2024limiting]], Appendix B) and a measured alignment between the two matrices in another ([[Top-Hessian subspace holds almost all of the gradient at a trained point]]). The shape — Gaussian or heavy-tailed — is where the literature disagrees, and the disagreement changes the dynamics the theory predicts.

> [!notation]
> - $\varepsilon_i$ — the label noise of the $i$-th example in the noisy linear teacher: a standard Gaussian, independent of the input.

## Intuition

A batch of $B$ examples gives a gradient that is the full gradient plus an error made of the deviations of the examples from the average. Three questions follow, and each has its own answer in the literature.

**How large is the error?** On average it shrinks like $1/\sqrt{B}$, but what the dynamics feel is not the variance of one step alone: the steps accumulate, and the quantity that survives in the continuous-time models is the scale of the fluctuations of the whole trajectory, the [[Noise scale of stochastic gradient descent]], which that note defines as the learning rate times the number of training examples over the batch size. That scale is what the empirical work on batch sizes measures, and it is the one number the noise enters the rest of the wiki through.

**In which directions does it point?** The examples are not exchangeable across parameter space: near a minimum, the per-example gradients vary most in the directions in which the loss curves most, so the covariance of the per-example gradient tends to follow the Hessian. When that holds, the noise is anisotropic in the same directions as the curvature, and the stationary distribution of the trajectory is no longer the Gibbs distribution of the training loss but of a modified loss whose curvature is $H^{-1}(H + \lambda I)$ — flatter in the sharp directions, steeper in the flat ones, and isotropic in the range of the Hessian when the weight decay is small. The trajectory then explores directions of very different curvature about equally, and the probability currents make it oscillate in phase space while it still diffuses, the exponent of that diffusion set by how the oscillations damp; the isotropy part is qualitative evidence from one projection of one network ([[kunin2024limiting]], Section 7), and the oscillations are what the source observes (Section 7, Figure 6).

**What is its shape?** The models above take the batch-gradient error to be Gaussian, by the classical central limit theorem. Another line of measurements says the tails of the gradient noise are heavy and the tail index stays well below two even at full batch, which would make the continuous-time limit a jump process instead of a diffusion: a trajectory driven by heavy-tailed noise can leave a narrow minimum without climbing over its walls, and in the continuous-time limit with heavy-tailed noise the metastability results say the process escapes narrow minima of any depth and spends more time in wide minima ([[simsekli2019tail]], Section 2). The two papers make different assumptions about the shape of the noise and neither accepts the other's; the wiki records both.

## The smallest model that shows it

The smallest model that shows the structure is least squares with a noisy linear teacher: labels $y_i = x_i^\top \bar\theta + \sigma \varepsilon_i$ with Gaussian noise, fitted by the squared loss. In this model the covariance of the per-example gradient is, near the optimum, $\sigma^2$ times the data covariance $X^\top X / n$, the Hessian of the loss: the noise covariance is proportional to the curvature, with a derivation under a noisy linear teacher and near stationarity ([[kunin2024limiting]], Appendix B). The trajectory of [[Stochastic gradient descent with momentum]] on this loss is then an Ornstein–Uhlenbeck process in phase space, solvable exactly, whose stationary distribution is Gaussian around the ridge solution and whose anisotropic diffusion makes the stationary distribution the Gibbs distribution of a modified loss rather than of the training loss, with a non-zero stationary probability current that drives oscillations ([[kunin2024limiting]], Sections 5 and 6).

The same model shows why the shape question matters. With Gaussian batch noise the continuous-time limit is a diffusion with continuous paths, and in the small-noise limit of the Brownian-driven process the first exit time from a basin depends exponentially on its height; with heavy-tailed noise of tail index below two the limit is a jump process, and the exit time depends on the width of the basin and the tail index, not its depth ([[simsekli2019tail]], Section 2, which states both facts for its own models). The stable family contains the Gaussian at $\alpha = 2$, where the Lévy motion coincides with a scaled Brownian motion ([[simsekli2019tail]], Section 2).

## Formal statement

The noise of the batch gradient, as the diffusion models of SGD take it:

![[Batch gradient is a centered Gaussian]]

The alternative to it, the standing hypothesis of the heavy-tailed measurements:

![[Gradient noise is a symmetric stable vector]]

The two conditions the covariance structure of the noise is read off in the sources that derive it, and the trajectory condition the modified-loss theory predicts:

![[Quadratic loss near a possibly singular minimum]]

![[Isotropic trajectory noise]]

What the noise does to the trajectory at the end of training, under the assumptions above ([[kunin2024limiting]], Assumption 4, which the source itself calls strong):

![[A resumed trajectory moves at a speed the batch size and momentum set]]

![[At the end of training the squared distance from the stopping point grows as a power law whose exponent the hyperparameters set]]

And the measurement on the other side of the shape dispute:

![[The tail index of SGD noise stays below two at every batch size]]

The speed statement is empirical and its prediction is exact only under the assumptions above it: the quadratic loss, the Gaussian noise with covariance proportional to the Hessian, constant hyperparameters. The source derives it for the stationary distribution of the Ornstein–Uhlenbeck process and checks it on resumed runs of a ResNet-18 on ImageNet: it estimates the one unknown constant, $\sigma^2 \operatorname{tr}(H)$, by resuming training of a model, measuring the average squared step and inverting the formula, and finds that with this single estimate the formula predicts the instantaneous speed of the sweep (an exact match, Figure 7). The power-law statement is the measurement of the exponent and the mechanism the source gives for it through the damping of the velocity oscillations; the source does not give a closed form for the exponent. The tail-index statement is a measurement of the distribution of the gradient noise at the parameters along the run, not of a stationary distribution, and its estimator is consistent for stable samples rather than proved for gradient noise.

## Evidence and limits

The scale of the noise is the best-established part. The noise scale is measured across tasks and predicts the critical batch size to the order of magnitude ([[mccandlish2018empirical]]), and runs with the same learning-rate-to-batch-size ratio follow approximately the same dynamics on an epoch time axis, as long as the discretization stays valid ([[jastrzebski2018three]]); both are on the [[Implicit regularization of SGD]] page. What the noise *is* beyond its scale is assumed more often than measured. The covariance proportional to the Hessian is derived for the noisy linear teacher ([[kunin2024limiting]], Appendix B) and assumed for networks, with the empirical support being the measured alignment of the gradient and Hessian subspaces ([[Top-Hessian subspace holds almost all of the gradient at a trained point]], [[Gradient covariance equal to the Hessian]]). The isotropy of the trajectory at the end of training is read off a two-dimensional projection of one resumed ResNet-18; the source calls the evidence qualitative.

The shape of the noise is where the record is contested, and the two sides are not only different answers but different mathematics. [[simsekli2019tail]] measure a tail index far below two in every configuration — 1.1–1.2 for the fully connected networks and 1.0–1.1 for the AlexNets on CIFAR-10, and below one in the under-parametrized regime — and argue from metastability theory that the dynamics they imply favour wide minima through jumps; [[kunin2024limiting]] keep the Gaussian assumption, discuss the objection in their Appendix A, and model the discretization and the stochasticity simultaneously to answer the criticism — Yaida's, as the source reports it — that SDE approximations take the time step to zero while keeping the noise finite. The measurements do not settle it: the tail index is estimated under the assumption that the noise is stable ([[simsekli2019tail]], Theorem 3), the estimates move through training ([[simsekli2019tail]], Section 4), and the Gaussian side has no direct measurement of the noise of its own ([[kunin2024limiting]], Assumption 1 and Appendix A). The wiki reads this as an assumption whose evidence is the fit of the diffusion models to the trajectory statistics; that reading is the wiki's, not either paper's. The page is `contested` for this reason: the scale is known, the covariance is modelled, the shape is argued.

## Relation to other ideas

- [[Implicit regularization of SGD]] is what the noise does to the solution: the noise scale is the single number that page keeps from this one.
- [[Stochastic differential equation approximations of SGD]] is the approximation every statement on this page rests on, and the conditions under which it is valid; the shape dispute is a dispute about which process the approximation converges to.
- [[Heavy-tailed gradient noise]] is the planned page for the shape dispute itself, and the evidence for and against it.
- [[Hessian spectrum]] and [[Top-Hessian subspace holds almost all of the gradient at a trained point]] are the curvature side of the covariance question: the noise follows the curvature where the gradient lives.
- [[Edge of stability]] is the sharpness dynamics of full-batch training, where there is no minibatch noise at all.
- [[Momentum]] is the other half of the phase-space picture: the velocity the momentum keeps is what oscillates, and the diffusion exponent of the trajectory is set by how those oscillations damp.
