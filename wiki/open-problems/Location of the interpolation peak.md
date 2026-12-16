---
type: open-problem
summary: "Can the first few epochs predict the width at which test error peaks in a network that learns its features?"
home: "[[Open problems]]"
prerequisites: ["[[Double descent]]", "[[Interpolation]]"]
status: open
review: draft
---

> [!open]
> Fix a data distribution, a training sample of $n$ examples, an architecture family indexed by width $m$, an initialization, a loss, an optimizer and a training horizon. Once each width is trained, let the *interpolation peak* be the width at which test error is largest near the point where training error first reaches approximately zero. Can a statistic of the first few epochs of training at each width predict that width?

## The question

No paper states this question as a conjecture, and the page states no conjecture of its own. The pieces of a precise statement exist separately, but no source combines them. The empirical work on deep networks of [[nakkiran2021deep]] locates a model-wise peak in the width near the width at which training error first reaches approximately zero, and changes of label noise, data augmentation or sample size move the width at which the model fits together with the peak. The theory of linear and fixed-feature models of [[gerace2021generalisation]], [[hu2024asymptotics]] and [[mignacco2020role]] identifies the peak with an interpolation or separability threshold that can be computed from the counts and the loss. The finite-width analysis of [[singh2022phenomenology]] ties the peak to the spectrum of the Hessian at the converged optimum and shows that the threshold is not tied to the raw parameter count. The epoch-wise analyses of [[heckel2020early]] and [[pezeshki2022multiscale]] show that a curve in training time has its own peaks and that feature learning proceeds on separated timescales or across layers. What is missing is a definition of a measurable early-epoch statistic, a target quantity such as the exact peak width or the ordering of widths by proximity to it, and a result relating the two.

The question is not about the existence of double descent, which is reported for many architectures and losses ([[nakkiran2021deep]]), and not about the exact shape of the epoch-wise curve, which is explained by different mechanisms ([[heckel2020early]], [[pezeshki2022multiscale]]). It asks whether the width location of the model-wise peak is already encoded in the first few epochs, when only a small fraction of the training budget is spent and before any width has reached interpolation. A precise statement would have to say what "first few epochs" means: a number of epochs or steps fixed independently of the width and sample size, and which trajectory quantity is measured — the training loss or error, a feature or kernel spectrum, a Hessian or Jacobian statistic, or a parameter displacement. It would also have to say whether prediction means an exact width, an interval, or only the correct ordering of widths, and whether the peak is a single maximum or a set of local maxima when the curve has several. No source the page cites states such a result or a conjecture with these choices fixed.

A second gap is the relation between model-wise and epoch-wise curves. [[nakkiran2021deep]] itself reports an epoch-wise peak at the time the network fits its training set, and its definition of [[effective model complexity|effective model complexity]] treats training time as one way of increasing the sample size that a procedure can fit; but [[heckel2020early]] argues that the epoch-wise curve is a superposition of bias-variance tradeoffs across layers and is not a consequence of controlling model complexity by early stopping. The feature-learning analysis of [[pezeshki2022multiscale]] attributes the epoch-wise curve to features with different learning timescales. Neither line of work connects an early-time observable to the width at which the model-wise peak occurs. A solution would have to say which of these pictures applies to the width sweep and whether the early-time ordering of widths by fit time or by feature change agrees with the ordering by peak width.

## What is known

**In deep networks the model-wise peak is empirical and is described through the point where training error reaches zero.** [[nakkiran2021deep]] reports the width, training-time and sample-size curves across convolutional networks, residual networks and transformers, with and without label noise:

![[Double descent in deep networks]]

The authors organize these observations around the effective model complexity of a training procedure ([[nakkiran2021deep]], Definition 1):

![[Effective model complexity]]

In the account of [[nakkiran2021deep]] the peak lies where the effective model complexity is comparable to the number of training examples, which is why changes that delay or advance fitting move the peak: label noise, data augmentation and additional training samples all move the width at which training error reaches zero in the experiments of Sections 5–7. The definition is a property of a training procedure after averaging over training sets and fitting to a tolerance; it is not an observable of the first few epochs of one run. The same paper measures an epoch-wise peak that occurs at the time the training error falls to zero, but it does not test whether early-epoch behaviour across widths predicts the width peak.

**In linear and fixed-feature models the interpolation peak is computable and sits at the interpolation or separability condition.** For a ridge-regularised linear predictor on the hidden manifold model, the peak occurs where the training loss reaches zero: at one random feature per sample for the squared loss and at the linear separability threshold for the logistic loss ([[gerace2021generalisation]]):

![[The double descent peak on the hidden manifold dataset sits at the interpolation threshold of the loss]]

For random features on the sphere with sample size and width growing at the same non-integer power of the input dimension, the limiting test error has a peak at the interpolation ratio $n=m$ ([[hu2024asymptotics]]):

![[At equal power scaling the test error of random features ridge regression peaks at interpolation and differs from the projection]]

The ridge penalty smooths and can remove the peak in a Gaussian mixture classification model ([[mignacco2020role]]):

![[Ridge regularization removes the interpolation peak on a two-cluster Gaussian mixture]]

These results of [[gerace2021generalisation]], [[hu2024asymptotics]] and [[mignacco2020role]] locate the peak through a condition on the counts, the penalty or the loss, but in all of them the features are fixed or the predictor is linear; there is no feature evolution.

**For finite-width networks trained with learned features, the peak is tied to the rank of the Hessian at the optimum.** [[singh2022phenomenology]] derives a population-risk lower bound from influence functions that depends inversely on the smallest nonzero eigenvalue of the Hessian at the optimum, and reports experiments on finite-width multilayer perceptrons:

![[The interpolation peak of a finite-width network sits where the smallest nonzero Hessian eigenvalue vanishes]]

The result of [[singh2022phenomenology]] turns the location of the peak into a condition on the converged Hessian: the rank transition between parameter-limited and sample-limited regimes is at $p \approx n$ for the squared loss with one output, while the cross-entropy experiments of the same source place the peak near $p \approx n$ with the entire Hessian vanishing there, and redundant input features can move the peak away from the raw parameter count. The source measures the Hessian only after training to convergence and leaves its vanishing-Hessian hypothesis for further work; it does not measure any early-epoch statistic across widths.

**The epoch-wise curve and early feature learning have been analysed without a width sweep.** [[pezeshki2022multiscale]] explains epoch-wise double descent in a linear teacher-student model with anisotropic input correlations by fast and slow features:

![[Epoch-wise double descent arises from features learned at different timescales]]

The model takes the sample size and input dimension to infinity with their ratio fixed, has a fixed modulation matrix and no width; the fast and slow features are given by the two singular values of the input modulation, not learned by a hidden layer. [[heckel2020early]] shows for wide two-layer networks and linear models that epoch-wise double descent is a superposition of bias-variance tradeoffs across the two layers in the network and across differently scaled features in the linear model, and is not explained by treating training time as effective model complexity:

![[Epoch-wise double descent is a superposition of bias-variance tradeoffs across the layers]]

Both [[pezeshki2022multiscale]] and [[heckel2020early]] show that early training time contains meaningful feature dynamics; neither constructs a predictor of the model-wise peak width or varies width.

**Early-epoch effects and the first steps of feature learning have been characterized in settings without a width sweep.** [[ba2022highdimensional]] proves that after any fixed number of first-layer gradient steps with a learning rate of order one and ridge regression on an independent sample, the test risk equals that of a Gaussian surrogate of the trained features:

![[Gaussian equivalence of the test risk after a fixed number of first-layer gradient steps]]

The theorem covers only a fixed number of steps (the source reports that the equivalence can fail when the first layer is trained longer), and its two-step protocol fits the output layer on fresh data, so it does not give the converged width curve. [[kleinman2024critical]] shows that an early gating deficit over the first epochs of a deep linear network decides which pathway learns all the features, while a deficit applied later has no such effect:

![[Early epochs decide the learned features in a deep linear network]]

The result of [[kleinman2024critical]] shows that early gating deficits in a deep linear network affect which features are learned; [[ba2022highdimensional]] proves Gaussian equivalence after a fixed number of first-layer steps in a two-layer network. Neither result measures a test-error peak in width.

## What a solution would have to show

In the setting of the model-wise peak of [[nakkiran2021deep]] and the finite-width criterion of [[singh2022phenomenology]], a solution would give either a controlled experiment or a theorem — ideally both — in a setting where all of the following are fixed while only the width changes: data distribution and sample size $n$, initialization distribution, loss, optimizer, learning rate, batch size and training horizon. It would choose a number of initial epochs and a statistic measured from the trajectory over those epochs at each width, and specify what the statistic predicts: the exact width of the peak, an interval around it, or the ordering of widths by proximity to it. It would then show that training all widths to the end of the horizon confirms the predicted location, and repeat the comparison over several draws of the data and initialization to separate a stable relation from a single-run correlation.

The results of [[nakkiran2021deep]], [[singh2022phenomenology]] and [[pezeshki2022multiscale]] suggest several candidate early statistics, and each leaves a concrete gap:

- **Early fit trajectory.** Since the empirical peak sits near the width where training error first reaches approximately zero ([[nakkiran2021deep]]), a predictor could extrapolate the early training-error curve across widths to the width that would fit $n$ examples at the horizon, or use the time to a fixed training-loss level. What is missing is a demonstration that the early part of the curve determines the time to fit, beyond the definition of [[Effective model complexity|effective model complexity]] that requires fitting to be observed, and a treatment of the epoch-wise curve where [[heckel2020early]] shows that fit time and peak are not related through a single complexity axis.
- **Early feature or kernel spectrum.** In fixed-feature models the peak is an interpolation condition on the training matrix ([[gerace2021generalisation]], [[hu2024asymptotics]], [[mignacco2020role]]), and the first-layer steps of [[ba2022highdimensional]] remain in a Gaussian-equivalent regime for a fixed number of steps. A predictor could measure the early feature spectrum, its displacement from initialization, or the early empirical kernel and ask whether its width-dependence matches the later peak. The gap is that Gaussian equivalence is proved only for a fixed number of steps and a fresh readout batch, while the peak location of [[singh2022phenomenology]] depends on the Hessian at convergence; no result connects the early spectrum to that Hessian.
- **Early curvature or Hessian spectrum.** [[singh2022phenomenology]] gives a location criterion in terms of the smallest nonzero eigenvalue of the Hessian at the optimum and shows its rank transition. A predictor could ask whether the Hessian or empirical neural tangent kernel measured during the first epochs already reveals the width of this transition. No source computes that early spectrum across widths or tests its relation to the converged one; the source's cross-entropy vanishing-Hessian hypothesis is left open and concerns the behaviour near the peak itself.
- **Timescales of feature learning.** [[pezeshki2022multiscale]] shows that features with smaller input variance are learned more slowly, and [[kleinman2024critical]] shows that early epochs decide which pathway learns a feature in a deep linear network. A predictor built on the timescales of feature growth across widths would have to explain why these timescales move the model-wise peak, which both papers leave out.

What these results leave out can be stated sharply. The fixed-feature results of [[gerace2021generalisation]], [[hu2024asymptotics]] and [[mignacco2020role]] have no learned feature evolution; the finite-width Hessian result of [[singh2022phenomenology]] uses the converged optimum and does not measure early epochs; the epoch-wise results of [[pezeshki2022multiscale]] and [[heckel2020early]] do not sweep width; the early-training results of [[ba2022highdimensional]] and [[kleinman2024critical]] concern risk equivalence after fixed steps, critical periods in a deep linear network, or the learned function, not the location of a width peak. No paper the page cites analyses an early-epoch statistic as a predictor of the final peak width, and no paper states a conjecture or an impossibility result about such a predictor; [[nakkiran2021deep]] does report train and test performance as a function of both model size and training epochs (Figures 9, 19 and 25).

## Approaches tried

- **Interpolation-point location from the training-error curve** ([[nakkiran2021deep]]). Fit networks across widths, locate the width at which training error first falls to approximately zero, and read the test-error peak there; quantify the procedure through effective model complexity. It established the movement of the peak with label noise, data augmentation and sample size across several architectures. It stopped at the fitted model: the procedure needs training to measure whether the model fits, and it does not define or test an early-epoch predictor of the width.
- **Influence functions and the Hessian spectrum at the optimum** ([[singh2022phenomenology]]). Express the population risk through an add-one-in expansion and bound it below by an inverse of the smallest nonzero Hessian eigenvalue at the optimum; compute the full Hessian spectrum across widths in small networks. It located the peak at the Hessian rank transition, explained the loss dependence and showed that redundant features move the threshold relative to raw parameter count. It stopped at the converged Hessian and at finite-width experiments; it proposes the vanishing-Hessian hypothesis for cross-entropy as an open question and does not analyse early time.
- **Asymptotic analysis of linear and fixed-feature models** ([[gerace2021generalisation]], [[hu2024asymptotics]], [[mignacco2020role]]). Compute the limiting test error of ridge regularised linear predictors or random features and read off the peak at interpolation or linear separability; vary the ridge penalty to see when the peak disappears. These approaches give closed-form peak locations and the effect of regularization (the hidden-manifold formulas of [[gerace2021generalisation]] by the replica method). They stopped at fixed features or linear predictors, where there is no feature-learning trajectory to predict from.
- **Epoch-wise dynamics from feature scales and layer-wise bias-variance** ([[pezeshki2022multiscale]], [[heckel2020early]]). Derive the training-time generalization curve for anisotropic linear teacher-student models by the replica method and bound early-stopped two-layer networks by a superposition of bias-variance tradeoffs; explain epoch-wise double descent through features or layers learned at different timescales. These approaches show that early time has a structured feature dynamics. They stopped at an epoch-wise curve without a width sweep: neither varies width across the sweep, relates the early curve to the model-wise peak location, or states a conjecture about predicting it.
- **First-step and early-epoch theory of feature learning** ([[ba2022highdimensional]], [[kleinman2024critical]]). Prove Gaussian equivalence of the test risk after a fixed number of first-layer steps in a two-step protocol, and show in a deep linear network that an early gating deficit determines the final features. These approaches delimit what early epochs can change in the features. They stopped short of the width curve: the equivalence is fixed-step and uses a fresh readout sample, the critical-period result has no width peak, and neither observes the model-wise peak location.
