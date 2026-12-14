---
type: phenomenon
aliases: [Deep double descent, Model-wise double descent, Epoch-wise double descent, Sample-wise non-monotonicity]
summary: Test error peaks where a model just manages to fit its training data, then falls again as the model grows further.
home: "[[Generalization]]"
prerequisites: ["[[Bias-variance decomposition]]", "[[Interpolation]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]", "[[Random features model]]"]
status: partial
review: draft
---

> [!claim]
> When a model is made large enough to fit its training data exactly, test error does not keep rising as the classical U-shaped curve predicts. It peaks at that point, the *interpolation threshold*, and then falls again as the model grows.

**Double descent** is the name that [[belkin2019reconciling]] gave to the shape of the test-error curve as a function of model capacity. Below the interpolation threshold the curve is the textbook one: error falls as the model becomes able to represent the signal, then rises as it starts to fit noise. At the threshold, where the model has just enough capacity to fit the training set exactly, the error peaks. Beyond it the error falls a second time. The curve joins two pictures that had seemed incompatible: the [[bias-variance decomposition|bias–variance trade-off]] of classical statistics, and the practice of training very large networks to zero training error.

```widget
id: double-descent-random-features
caption: The test error of a [[random features model]] with the ReLU activation, fitted by ridge regression, against the number of features per sample. With almost no penalty the error peaks where the number of features equals the number of samples. Raise the penalty and the peak shrinks, then disappears. This is a simulation at a small size, with $n = 40$ samples in $d = 10$ dimensions and an average over 20 draws of the data and of the features; it is not the limiting formula of [[Asymptotic test error of random features ridge regression]]. The target is linear, and the inputs and the first-layer weights are uniform on spheres, as in that theorem.
```

## The phenomenon

Three versions of the curve are reported ([[nakkiran2021deep]]), and that paper unifies them by defining the [[effective model complexity]] of a training procedure.

- **Model-wise.** Fix the training set and grow the model. Test error peaks near the smallest model that reaches zero training error.
- **Epoch-wise.** Fix a sufficiently large model and train for longer. Test error can fall, rise and fall again as a function of training time.
- **Sample-wise.** Fix the model and add training data. In a range around the threshold, more data makes test error *worse*, because adding data moves the threshold towards the model.

The curve was reported across model families. [[belkin2019reconciling]] found it for random Fourier and random ReLU features, for fully connected networks with one hidden layer, for random forests and for boosted trees, on image, speech and text data. The paper analyses the random features model in the most detail: there the number of features is the capacity and the minimum-norm fit is computable.

![[Double descent in random Fourier feature models]]

![[Double descent in deep networks]]

## The smallest model that shows it

Take linear regression and let the number of features grow. There are $n$ training points $(x_i, y_i)$ with $x_i \in \mathbb{R}^p$ and $y_i = x_i^\top \beta + \varepsilon_i$, where the noise has variance $\sigma^2$ and the signal has strength $\lVert \beta \rVert^2 = r^2$. Fit by least squares, and when many parameter vectors fit exactly ($p > n$) take the one of smallest norm (see [[Pseudoinverse and least squares]]).

![[Minimum-norm least squares estimator]]

This is not an arbitrary choice among the interpolating solutions. It is the one that gradient descent finds (see [[Minimum-norm interpolation]]).

![[Gradient descent from zero converges to the minimum-norm least squares solution]]

The error of this estimator can be computed exactly when the number of features and the number of samples are both large.

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

```widget
id: double-descent-least-squares
caption: The risk of the [[minimum-norm least squares estimator]] against the number of parameters per sample. The curve and the two shaded parts are the limit in [[Asymptotic risk of minimum-norm least squares with isotropic features]], in units of the noise variance $\sigma^2$, so that the signal strength $r^2$ is the signal-to-noise ratio. The dots are a simulation at a finite size: the [[out-of-sample prediction risk]] for inputs with independent standard normal entries, averaged over several draws of the inputs. They approach the curve as $n$ grows.
```

Each part of the formula can be read directly.

- **Below the threshold** ($\gamma < 1$) the model is correctly specified and the estimator is unbiased, so all of the error is variance. It grows without bound as $\gamma \to 1$.
- **Above the threshold** ($\gamma > 1$) the variance term $\sigma^2 / (\gamma - 1)$ *falls* as parameters are added. A bias term appears, because $n$ equations determine only an $n$-dimensional projection of $\beta$, which holds a fraction $1/\gamma$ of the signal.
- **At the threshold** the risk diverges.

The divergence has a simple origin. Label noise enters $\hat\beta$ through the inverses of the non-zero singular values of $X$. By the [[Marchenko-Pastur law]], the non-zero eigenvalues of $X^\top X / n$ fill the interval from $(1 - \sqrt{\gamma})^2$ to $(1 + \sqrt{\gamma})^2$, and the lower edge reaches zero exactly at $\gamma = 1$. A square design matrix is almost singular: there is a single parameter vector that fits the data, and it has to amplify the noise enormously to do so.

> [!warning] What this model leaves out
> Every feature carries signal and the model is correctly specified at every size, so there is no first descent: below the threshold the risk only rises. And although the risk falls beyond the peak, it tends to $r^2$, the risk of predicting zero, as $\gamma \to \infty$. The full curve, with a first descent and a second descent, needs a model in which adding parameters also improves the approximation of the target. The misspecified linear model analysed in the same paper is one, and the [[random features model]] is another ([[mei2022generalization]]).

## Explanations

Past the threshold, infinitely many parameter vectors fit the training data exactly, and the outcome depends on which one the training algorithm returns. Gradient descent on least squares returns the one of minimum norm (see [[Implicit bias of gradient descent]]). As parameters are added, the norm needed to fit the data falls: the fit to the noise is spread over many directions, each of which matters little for prediction. For linear regression, [[bartlett2020benign]] characterize when the minimum-norm interpolant predicts almost as well as possible: the number of directions that are unimportant for prediction must significantly exceed the sample size. This is [[benign overfitting]], and it requires [[overparameterization]].

For a target that lies in the RKHS of the Gaussian kernel and noiseless labels, the bound of Theorem 1 holds for every interpolating function in the space, and its right-hand side is smallest for the interpolant of smallest norm; the paper reads this as a justification for the small-norm bias ([[belkin2019reconciling]], Appendix A).

![[Any interpolating function in the Gaussian-kernel RKHS is uniformly close to the target]]

The peak itself is a variance effect, and the variance has more than one source.

![[Variances behind the double descent peak]]

[[dascoli2020double]] show that averaging the predictions of $K$ independently initialized estimators suppresses the label-noise and initialization variances, and that the over-fitting peak at the interpolation threshold is attenuated by it; past the threshold, sending $K$ to infinity has the same effect as sending the number of features per sample to infinity.

## How robust is it?

The estimators above interpolate the training data with no penalty on the parameters. Standard practice removes or shrinks the peak.

![[Optimal ridge regression is monotone in the sample size]]

![[Optimal ridge regression is monotone in the model size]]

[[nakkiran2021optimal]] report that tuned $\ell_2$ regularization also mitigates double descent empirically in more general models: a random ReLU feature classifier on Fashion-MNIST, where the number of features is the width of a two-layer network, and a five-layer convolutional network on CIFAR-100 without label noise, a setting chosen because the peak is there with none. In the models the paper studies, the test error of the optimally-regularized models is largely monotonic.

The peak is also older than its name. [[advani2020high]], in a preprint from 2017, found in high-dimensional linear models that overtraining is worst when the effective number of free parameters equals the number of samples, and can be reduced by making the network either smaller or larger. [[loog2020brief]] point to still earlier observations of a peak where the number of features equals the number of samples.

## What is not understood

The theorems above concern linear models and models with fixed features. For networks that learn their features there is no comparable theory, and the organizing statement is a hypothesis that its authors call informal. It is phrased in terms of how much data a training procedure can fit.

![[Effective model complexity]]

![[Generalized double descent hypothesis]]

The epoch-wise version of the curve has a proposed explanation that does not go through the hypothesis. [[heckel2020early]] show that for early stopped least squares on a linear model and, as a bound, for a wide two-layer ReLU network, the peak as a function of training epochs is a superposition of bias-variance tradeoffs; for the linear model, scaling the stepsizes of the features removes the peak by a proposition, and for the two-layer network the source measures that a smaller stepsize for the second layer removes it. For the convolutional networks the source measures the curve too: for the 5-layer convolutional network it finds the differing layer speeds as the cause, and for the ResNet-18 it states them as a hypothesis it tests. The source states that epoch-wise double descent is not a result of controlling the model complexity with early stopping, which speaks against the [[Generalized double descent hypothesis|hypothesis]]'s account of the epoch-wise curve; it does not measure the effective model complexity of the procedures it studies, so it does not refute the hypothesis.

![[Epoch-wise double descent is a superposition of bias-variance tradeoffs across the layers]]

The width curve has a further twist under noise. [[xue2024final]] report that under a large noise-to-sample-size ratio the test loss in the width rises a last time instead of descending a second time, so that the best width is intermediate.

![[Under a large noise-to-sample-size ratio the test loss in the width has a final ascent]]

Where the threshold lies for a given architecture, optimizer and dataset, and how the curve changes once features are learned and not fixed, are open.

## See also

- [[Benign overfitting]], for when interpolating noise is harmless.
- [[Effective ridge regularization]], for how extra parameters regularize.
- [[Jamming transition in neural networks]], for the interpolation threshold viewed as a constraint-satisfaction transition.
- [[Kernel regression learning curves]], for test error as a function of sample size in kernel models.
