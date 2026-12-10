---
type: concept
summary: "Having far more parameters than training examples, and why it helps instead of hurting."
home:
  - "[[Generalization]]"
  - "[[Scale and emergence]]"
prerequisites: ["[[Linear regression]]", "[[Double descent]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]"]
explains: []
status: established
review: draft
---

> [!claim]
> A model with far more parameters than training examples can generalize better, rather than worse, once the training method selects a particular interpolating solution.

**Overparameterization** is the regime in which a model has more trainable parameters than training examples. By itself, that comparison says little: the extra parameters may fit noise, or they may give the optimizer and the data enough freedom to find a predictor that works well beyond the training sample. The useful question is therefore not whether a model *can* interpolate, but which interpolating solution it reaches, how prediction risk depends on model size, and what structure in the data makes interpolation harmless. The exact solvable models collected here make those questions precise; [[Double descent]] describes the characteristic risk curve, [[Benign overfitting]] describes a broad sufficient mechanism, and [[Implicit bias of gradient descent]] describes the selection problem.

```widget
id: double-descent-least-squares
caption: The limiting risk of the [[minimum-norm least squares estimator]] on isotropic features, computed from [[Asymptotic risk of minimum-norm least squares with isotropic features]] and compared with finite-sample simulations. The curve separates the variance and squared-bias limits and shows the peak at the interpolation threshold.
```

## Intuition

The word *overparameterization* is often used as though parameter count alone explained generalization. In the solvable models on this page, it does not. It changes the geometry of the fitting problem: below the interpolation threshold there are fewer parameters than samples and least squares has a unique solution; above it there are many exact solutions, and the estimator or optimizer selects one. The risk then depends on the selected solution and on the covariance of the inputs, not only on the number of parameters.

This is why the parameter-to-sample ratio is a useful scale. In the overparameterized regime, the source explains the rise of the bias by the fact that the min-norm estimate lies in the row space of $X$, which accounts for less and less of the ambient feature space as $p$ grows, and gives the fall of the variance separately [[hastie2022surprises]].

The name *benign overfitting*, defined in [[Benign overfitting]], refers to the second possibility: the model fits the training labels, including their noise, while its prediction risk stays close to the noise floor. The mechanism is not magic. As $p$ grows, the source says the minimum-$\ell_2$-norm solution generally has a smaller $\ell_2$ norm because its components are distributed over more columns; the variance of the estimator falls with $\gamma$ [[hastie2022surprises]]. Hastie et al. give an exact linear-feature calculation in which the norm rises to the interpolation threshold, diverges there and falls beyond it, a profile the source calls somewhat similar to that of the risk [[hastie2022surprises]].

## The smallest model that shows it

The smallest exact model is linear least squares with isotropic features, more parameters than samples, and additive noise. The input has independent entries with mean zero and variance one. The [[minimum-norm least squares estimator]] is the least squares solution of smallest Euclidean norm, so it interpolates whenever the data matrix has full row rank. Its risk can be calculated in the proportional limit.

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

Below the interpolation threshold, the risk is pure variance and grows as the number of parameters approaches the number of samples. At the threshold, the limiting expression diverges. Above it, the risk has two parts: a bias that rises with the parameter-to-sample ratio and a variance that falls. Their sum produces the second descent. The figure at the top of this page shows this calculation with finite-sample simulations.

The same source also gives the limiting norm of the estimator. It rises to the interpolation threshold and then falls, a profile the source calls somewhat similar to that of the risk [[hastie2022surprises]].

![[The limiting norm of minimum-norm least squares falls beyond the interpolation threshold]]

A second exact model adds a nonlinear random-features map. Under the stated standardization conditions its limiting variance and Bayes bias agree with the isotropic linear model, which the source reads as evidence that the isotropic calculation is likely to hold in substantially greater generality [[hastie2022surprises]].

![[The risk of minimum-norm least squares in the nonlinear random features model is universal]]

These results do not prove that every overparameterized network generalizes. They identify a mechanism and a boundary: exact asymptotics in a linear or random-features model, with an explicit estimator and a specified data distribution.

## Formal statement

The formal statements distinguish the well-specified and misspecified cases. In the well-specified isotropic model, the risk of minimum-norm least squares has the bias–variance form above. In the misspecified model, part of the signal lies in unobserved features; the learner observes only a fraction of the total signal.

![[Misspecified linear model with unobserved features]]

![[Signal captured by the observed features]]

![[Risk of minimum-norm least squares in a misspecified isotropic model]]

The misspecified risk has four parts: an irreducible misspecification bias, an ordinary bias, a misspecification variance caused by the unobserved features, and the ordinary variance. If the observed features capture a growing fraction of the signal as the model grows, the source derives conditions under which the global minimum lies beyond the interpolation threshold.

![[Signal captured by the observed features grows with the model size]]

![[Minimum-norm least squares can be best far beyond the interpolation threshold]]

The latent-space model gives a further example. The source reports that the optimally tuned ridge penalty gives a risk monotone decreasing in $\gamma$ (its item 2). It separately says that the noise in the observed features acts as an extra ridge term, if the approximation $K(X,X)\approx K(\overline{X},\overline{X})+\eta^2I_n$ holds [[hastie2022surprises]].

![[The risk of ridge regression decreases monotonically with the model size in the latent space model]]

## Evidence and limits

The exact results apply in proportional limits, not at arbitrary finite sizes. They also specify the feature distribution, estimator and target. Hastie et al. prove their isotropic linear and nonlinear random-features statements under the stated moment and standardization conditions [[hastie2022surprises]]. The latent-space and ridge conclusions in Section 6.2 are read from the source's specialized formulas and plotted curves rather than presented as a separate theorem [[hastie2022surprises]].

As the source notes, in both its settings the features $X$ are observed and not learned, and learning them could significantly change some aspects of the behaviour of an interpolator [[hastie2022surprises]]. Neyshabur, Tomioka, Salakhutdinov and Srebro report network experiments in which test error continues to improve as width grows past zero training error, and interpret this as implicit regularization; that interpretation is not a theorem and the experiments are for the architectures and datasets in the paper [[neyshabur2017geometry]].

## Relation to other ideas

- [[Double descent]] is the risk curve as model size passes the interpolation threshold.
- [[Benign overfitting]] is the possibility that fitting noise has little or no prediction cost under suitable data structure.
- [[Interpolation]] concerns exact fitting of the training data; this page concerns what happens to prediction risk once that fit is possible with many parameters.
- [[Implicit bias of gradient descent]] supplies the selection rule that turns an underdetermined training problem into a particular estimator.
- [[Minimum-norm interpolation]] is the central exact mechanism in the linear least-squares models above.
- [[Effective ridge regularization]] explains how unused or low-variance directions can regularize an interpolating predictor.
- [[Kernel regression learning curves]] connects the exact linear results to covariance spectra and source conditions.
- [[Neural scaling laws]] concerns how loss changes with scale over broad ranges; the models here isolate particular mechanisms behind one part of that behaviour.