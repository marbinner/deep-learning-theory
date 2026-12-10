---
type: concept
summary: "Fitting the training data exactly, noise included, and still predicting well."
home: "[[Generalization]]"
prerequisites: ["[[Linear regression]]", "[[Bias-variance decomposition]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]"]
explains: ["[[Benign overfitting]]", "[[Double descent]]"]
status: partial
review: draft
---

> [!claim]
> A predictor can fit every training label exactly, including the noise in them, and still predict nearly as well as the best predictor that never saw the data; whether it does depends on the data, not on the fact of the exact fit.

**Interpolation** is the regime in which a trained model reproduces every training label exactly, $f(x_i) = y_i$ for every training input $x_i$ ([[Interpolation of the training data]]). It is the regime modern practice lives in: networks are built large enough to reach zero training loss, and [[belkin2019reconciling]] describe the practice as designing the network so that training can interpolate the data. Classically, an exact fit was the signature of overfitting: the textbook reading is that "a model with zero training error is overfit to the training data and will typically generalize poorly" ([[belkin2019reconciling]]). The question this page is about is whether that reading survives in the overparameterized regime, where a model has more parameters than training examples and an exact fit reproduces the label noise as well as the signal. It does, when the data allow it, and the reason is a property of the data: the noise can be put into directions of the parameter space that matter little for prediction ([[bartlett2020benign]]).

```widget
id: double-descent-least-squares
caption: The [[out-of-sample prediction risk]] of the [[minimum-norm least squares estimator]] on isotropic features against the ratio $p/n$ of parameters to samples, in units of the noise variance, split into its variance (lower area) and squared bias (upper area). The curves are the limit in [[Asymptotic risk of minimum-norm least squares with isotropic features]]; the dots are a simulation at finite $n$, averaged over draws of the inputs. The peak is the interpolation threshold: below it every parameter is pinned by the data, above it the fit to the noise is spread over many directions and the variance falls.
```

## Intuition

An exact fit has to reproduce the label noise, so the question is not whether the noise enters the fit but where. In [[Linear regression]] with $p$ parameters and $n$ samples, the labels are $y_i = x_i^\top \theta^\star + \varepsilon_i$, and an exact fit $\hat\theta$ solves $X\hat\theta = y$; the noise $\varepsilon$ is part of $y$ and therefore part of the solution. What the fit does with it depends on the covariance $\Sigma$ of the inputs: the magnitude of the variance in different directions determines both how the label noise gets distributed across the parameter space and how errors in parameter estimation in different directions in parameter space affect prediction accuracy ([[bartlett2020benign]]). When the input space has many low-variance directions, the noise can be hidden in them, and the exact fit predicts almost as well as the best linear predictor. When every direction carries signal, as in the isotropic model of the figure, the risk tends to $r^2$, the risk of predicting zero, as the number of parameters grows.

The figure shows the isotropic case. Below the interpolation threshold $p = n$ the design matrix has full column rank, the exact fit is unique, and its risk is all variance ([[Gradient descent from zero converges to the minimum-norm least squares solution]]); it diverges as the two sizes meet, because a square design matrix is almost singular. Above the threshold the exact fit is no longer unique, and the estimator that theory analyses, the one of smallest norm, spreads the fit to the noise over the extra directions: the variance term falls as $p/n$ grows. The exact fit is thus not a single event but a boundary: the same condition, $p \ge n$, separates a unique fit from an affine set of them, and what happens to the noise differs on the two sides.

## The smallest model that shows it

Linear regression is the setting in which an exact fit can be computed exactly, and so the price of one can be read off. With $n$ samples in $\mathbb{R}^p$ and $p > n$ and a design matrix of rank $n$, the equations $X\hat\theta = y$ have an affine set of solutions of dimension $p - n$; every one of them reproduces the labels, noise included. The estimator that the theory singles out is the solution of smallest norm,

$$\hat\beta = (X^\top X)^{+} X^\top y,$$

the [[minimum-norm least squares estimator]]. It is not an arbitrary choice among the exact fits: it is the one that gradient descent from zero initialization converges to, with a step size at most $1/\lambda_{\max}(X^\top X)$ and in the limit of infinitely many steps ([[Gradient descent from zero converges to the minimum-norm least squares solution]]), and the limit of ridge regression as the penalty vanishes.

The risk of this estimator has a closed form in the proportional limit, where $n$ and $p$ grow together with $p/n \to \gamma$.

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

The formula has two regimes, and a threshold between them. For $\gamma < 1$ the exact fit is unique, there is no bias and the risk is the variance $\sigma^2 \gamma / (1 - \gamma)$, which diverges at the threshold. For $\gamma > 1$ the variance falls as $\sigma^2 / (\gamma - 1)$ while a bias $r^2 (1 - 1/\gamma)$ appears, because $n$ equations determine only an $n$-dimensional projection of the true coefficient vector. The peak at $\gamma = 1$ is the interpolation threshold, and the fall beyond it is the second descent of [[Double descent]].

The risk of this model tends to $r^2$, the risk of predicting zero, as $\gamma \to \infty$, and its covariance has no low-variance tail: $r_0(\Sigma)/n = p/n$ does not go to zero. The exact fit is harmless only when the covariance has the shape that [[Benign overfitting]] describes, and the next statement says what every exact fit pays before any estimator is chosen.

## Formal statement

Two statements pin down the price of an exact fit. The first is a lower bound that holds for every estimator that interpolates, whatever algorithm produced it.

![[Every exact fit of noisy labels costs at least the noise seen through the inverse design]]

The bound is the label noise seen through the inverse Gram matrix of the whitened training inputs. It does not depend on the estimator, only on the training sample and the noise; the ideal interpolator attains it. Its order for Gaussian features is what [[The fundamental price of interpolation is of order n over m]] computes.

![[The fundamental price of interpolation is of order n over m]]

Every exact fit pays at least of order $\sigma^2 n/m$ for heavy-tailed, for sub-Gaussian and for Gaussian features; the ideal interpolator pays no more for Gaussian features and for independent sub-Gaussian entries of unit variance, so the two bounds match up to constants in those two cases. The lower bound is of order $\sigma^2 n/m$, so it stays a constant times $\sigma^2$ when $m = \gamma n$ with $\gamma > 1$ fixed; the source reads this as saying that extreme overparameterization is essential for harmless interpolation, since the price vanishes only when $m$ grows faster than $n$.

For the minimum-norm estimator specifically, [[bartlett2020benign]] characterize when the exact fit predicts nearly as well as the best linear predictor, in terms of the effective ranks of the covariance.

![[Effective ranks characterize benign overfitting in linear regression]]

The three conditions of the theorem say where the noise goes: the total variance must be small compared with $n$, the index at which the tail's effective rank reaches $qn$ must be small compared with $n$, and the tail's effective rank must be large compared with $n$. When they hold the risk is small; when $k^\star$ is at least a constant times $n$ the expected risk is at least $\sigma^2/c$, and the theorem's last paragraph bounds the risk below by a multiple of $\lVert\theta^\star\rVert^2 \lVert\Sigma\rVert$ when the first effective rank is large. The source states the equivalence for a sequence of covariances and the limit $n \to \infty$ (its Section 3.1): the exact fit is benign when $\Sigma_n$ has many low-variance directions for the noise to occupy, and the source's necessary condition drops a logarithm from the first of the three.

## Evidence and limits

The theoretical statements are about linear regression with fixed features, and the evidence for the phenomenon beyond them is empirical. [[zhang2017understanding]] showed that standard networks reach zero training error on randomly labelled data, where the labels carry no signal at all: an exact fit exists and training finds it, while the test error is at chance.

![[Deep networks fit random labels]]

The same networks trained on partly corrupted labels still fit perfectly, and their test error rises with the corruption towards the chance level: an exact fit of noisy labels is compatible with a test error well below chance, and the harm grows steadily with the number of wrong labels.

![[Deep networks fit corrupted labels and lose accuracy gradually]]

These results are measurements on image classifiers, not theorems about them. The linear theory does not apply to them directly: [[bartlett2020benign]] say that their assumptions do not apply in the neural tangent kernel regime, because the covariates there are not a linearly transformed vector with independent components, and that extending the results to networks that learn their features is an important open problem. [[zhang2017understanding]] say that the reasons optimization is empirically easy must be different from the true cause of generalization.

Three limits of the theory are worth stating. The order of [[The fundamental price of interpolation is of order n over m]] is proved for heavy-tailed, for sub-Gaussian and for Gaussian features; the upper bound of their Corollary 2 covers Gaussian features and, in its second part, independent sub-Gaussian entries of unit variance. The upper bound is for the ideal interpolator, a benchmark that depends on the true coefficient vector and need not be computable. And the characterization of [[Effective ranks characterize benign overfitting in linear regression]] assumes independent coordinates of the whitened inputs; [[tsigler2022benign]] remove that assumption at the price of a condition number assumption on the tail, and extend the analysis to ridge penalties.

![[Ridge regularization preserves benign overfitting in the tail]]

For kernel machines there is a theorem in the noiseless case: any interpolating function in the Gaussian-kernel RKHS is uniformly close to a target in that space, with an error that falls as the sample size grows ([[belkin2019reconciling]], Appendix A). The bound needs noiseless labels and a target inside the space, and it bounds the approximation error rather than the prediction risk, so it does not cover the measurements above.

![[Any interpolating function in the Gaussian-kernel RKHS is uniformly close to the target]]

## Relation to other ideas

- [[Double descent]] is the curve of the test error against model capacity, whose peak is the interpolation threshold. The exact fit is the boundary that the peak marks.
- [[Benign overfitting]] is the favourable side of the threshold: the exact fit costs almost nothing. This page is the regime itself; benign overfitting is the question of when it is harmless.
- [[Memorization of random labels]] is the extreme case: labels with no signal, fitted exactly. It shows that an exact fit always exists in an overparameterized model and that training finds one, and says nothing about what the fit predicts.
- [[Minimum-norm interpolation]] is the algorithmic side: which exact fit gradient descent finds. The statements above are about the minimum-norm exact fit or about every exact fit.
- [[Implicit bias of gradient descent]] is the general question of what the optimizer selects among the exact fits.
- [[Overparameterization]] is the regime $p > n$ in which an exact fit is harmless or not; the statements above say what the extra parameters do once the fit is made.
- [[Generalization puzzle]] is the observation that [[zhang2017understanding]] report: traditional measures of model complexity struggle to explain the generalization of large networks, which fit random labels and real ones alike.