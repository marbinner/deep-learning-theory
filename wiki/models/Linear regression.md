---
type: model
aliases: [Least squares regression, Linear least squares]
summary: Least squares in high dimension, with and without ridge, where interpolation can be analysed exactly.
home: "[[Model systems]]"
prerequisites: ["[[Pseudoinverse and least squares]]", "[[Bias-variance decomposition]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
explains: ["[[Double descent]]", "[[Benign overfitting]]"]
review: draft
---

> [!claim]
> Linear regression fits a label by a linear function of the input under squared error. It is the smallest model in which the number of parameters can exceed the number of samples, and the one in which interpolation, the choice among interpolants, and the double descent of the risk are all computed exactly.

**Linear regression** is the model in which the label is a linear function of the input and the coefficients are fitted by least squares. It has one size besides the sample size, the number of parameters $p$, which is also the input dimension when the model regresses on the raw inputs. A single ratio, $p/n$, therefore controls the behaviour. Below one, when the design matrix has full column rank, the least squares estimator is unique. Above one, when its rank is $n$, many parameter vectors fit the data exactly and the estimator has to be chosen among them.

That ratio is what makes the model useful to theory. It is the smallest setting in which parameters can outnumber samples, and it is the one in which the risk of the resulting estimator has a closed-form limit. The figure below shows the risk against $p/n$. In the case shown, it rises while the parameters are fewer than the samples, diverges as the two meet, and falls once the parameters outnumber the samples.

```widget
id: double-descent-least-squares
caption: The risk of the [[minimum-norm least squares estimator]] against the ratio $p/n$ of parameters to samples, for noise of variance one. The curves are the limit of [[Asymptotic risk of minimum-norm least squares with isotropic features]], split into its variance and its squared bias; the dots are a simulation at finite $n$, which computes the [[out-of-sample prediction risk]] given the inputs in closed form and averages over draws of the inputs.
```

## Definition

![[Linear regression (definition)]]

Two estimators are studied. With a penalty $\lambda > 0$ the ridge estimator is unique and shrinks the coefficients towards zero. With $\lambda = 0$ it is ordinary least squares: unique when $X$ has full column rank, and otherwise the choice falls on the [[minimum-norm least squares estimator]]. Most of this page is about that choice, because it is the limit of ridge regression as the penalty vanishes and the solution that gradient descent reaches from zero.

## When there are more parameters than samples

The design matrix has $n$ rows, so its rank is at most $n$. When $p > n$ and $X$ has rank $n$, the equations $X\theta = y$ are consistent and leave an affine set of dimension $p - n$ of exact fits. Every vector in that set reproduces the labels, including the noise in them, and the training error is zero.

The minimum-norm solution is the unique exact fit that lies in the row space of $X$, and it is given by the pseudoinverse:

$$\hat\beta = (X^\top X)^{+} X^\top y .$$

This is not an arbitrary convention. Gradient descent on the least squares loss, started at zero, stays in the row space and converges to this vector.

![[Gradient descent from zero converges to the minimum-norm least squares solution]]

So the estimator that the theory analyses is the one that the simplest training procedure returns. In this model the implicit bias of the optimizer is not a puzzle but a computation.

## Why theory uses it

- **The risk is a closed form.** For fixed training inputs, the estimator is a linear function of the labels, so the [[out-of-sample prediction risk]] splits into a squared bias and a variance: the bias is the squared norm of the part of $\beta$ that the row space of $X$ misses, and the variance is a trace over the sample covariance. In the proportional limit, where $n$ and $p$ grow together with $p/n \to \gamma$, those quantities have limits from [[random matrix theory]]. The whole risk curve is then an explicit function of $\gamma$, the signal strength and the noise variance. This is why the model is the standard testbed for [[high-dimensional asymptotics]]: an effect that can be derived here need not be simulated, and a mechanism that is visible in the formula can be checked against networks.
- **It is the linearization of a network.** In the lazy regime the weights of a wide network barely move, and the network is well approximated by its first-order expansion around the initialization. With $\theta = \theta_0 + \beta$, the prediction becomes $f(x; \theta_0) + \nabla_\theta f(x; \theta_0)^\top \beta$. After subtracting the constant, fitting the labels is linear regression on the features $\nabla_\theta f(x; \theta_0)$, with one parameter per network parameter. The linearization is the setting of the [[neural tangent kernel]]; the resulting model is the [[random features model]] ([[hastie2022surprises]], Section 1.2).
- **It isolates what feature learning adds.** Because the features are observed and never change, every effect in this model comes from the number of parameters, the geometry of the inputs and the choice of estimator. A phenomenon that the model does not show is therefore a candidate for [[feature learning]]: the [[lazy and rich regimes]] are defined by what happens when the features move.

## What it reproduces

**Double descent.** [[belkin2019reconciling]] named the curve after observing it empirically across model classes. Least squares is the setting in which it was then derived exactly. Beyond the interpolation threshold the variance falls as parameters are added, because the fit to the noise is spread over more directions, so the risk descends a second time.

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

Below the threshold all of the risk is variance, and it diverges as $\gamma \to 1$: a square design matrix is almost singular, and the unique fit has to amplify the label noise. Above it a bias appears, because only an $n$-dimensional projection of the true coefficient vector is determined by the data, while the variance falls. The two terms move in opposite directions, which is the shape in the figure.

**Benign overfitting.** Above the threshold the estimator fits the noisy labels exactly, yet its risk can be close to the best possible. [[bartlett2020benign]] characterize when this happens for the minimum-norm interpolant. The two effective ranks of the covariance have to separate: the overall effective rank must be small compared with $n$, and the effective rank of the low-variance subspace must be large compared with $n$, so that the label noise can be absorbed in directions that matter little for prediction. This is [[benign overfitting]], and it needs [[overparameterization]]: the number of unimportant directions, not merely the number of parameters, is what has to exceed the sample size.

**The interpolation threshold is real but removable.** The peak belongs to the unregularized estimator. With the penalty chosen optimally, the expected risk is monotone in the sample size and in the model size, so adding data or parameters never hurts.

![[Optimal ridge regression is monotone in the sample size]]

![[Optimal ridge regression is monotone in the model size]]

These statements are non-asymptotic: they hold for every finite $n$ and $p$ in their settings, not only in a limit. The price is that the penalty has to be tuned, and that the model in the second statement regresses on a random projection of isotropic Gaussian inputs, rather than on the raw inputs.

## What it leaves out

- **The features do not move.** The inputs $X$ are observed, not computed by a trained network. The derivation from a network needs the lazy regime, in which the weights stay close to their initialization; when the representation itself is learned, the model no longer describes the predictor. [[hastie2022surprises]] state this limitation explicitly in Section 1.2, and [[limitations of the kernel regime]] collects what changes when features move.
- **There is one size, not two.** The number of parameters equals the input dimension, so the model cannot separate "more parameters" from "more features". The [[random features model]] exists precisely to make those two sizes independent.
- **The clean formula needs isotropic features and a well-specified target.** With a general covariance the risk also depends on how the coefficient vector aligns with the eigenvectors of $\Sigma$, and the curve is no longer a function of $\gamma$ alone. With a misspecified target the bias can fall as parameters are added, which produces a genuine first descent; in the well-specified isotropic model the risk only rises before the threshold. The source treats both extensions in Sections 4 and 5.
- **Tuned ridge is not universally monotone.** The monotonicity theorems need isotropic covariates and independent noise. [[nakkiran2021optimal]] give a counterexample in two dimensions with non-Gaussian covariates and heteroscedastic noise, and for non-isotropic Gaussian covariates they need a regularizer that uses the population covariance. "Optimal regularization removes double descent" is therefore a statement about a class of linear problems, not a general law.
- **The exact curve is a limit.** The closed form is asymptotic, with $n$ and $p$ growing together. The source also proves non-asymptotic approximations with error bounds, and the dots in the figure show how close the limit is at a finite size. The model says nothing about classification, discrete labels or a non-quadratic loss.

## See also

- [[Double descent]] for the phenomenon this model explains, and [[interpolation]] for the fitting it performs.
- [[Random features model]] and [[kernel ridge regression]] for the models that keep the exact solvability and add a feature map.
- [[Minimum-norm interpolation]] for the algorithmic side of the selection among interpolants.
- [[Benign overfitting]] and [[overparameterization]] for what the extra parameters do.
- [[Pseudoinverse and least squares]] and [[bias-variance decomposition]] for the background mathematics.
