---
type: phenomenon
summary: "Interpolating noisy labels can cost almost nothing in test error when the data has many unimportant directions."
home:
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: ["[[Interpolation]]"]
frameworks: ["[[High-dimensional asymptotics]]", "[[Random matrix theory]]"]
models: ["[[Linear regression]]"]
status: partial
review: draft
---

> [!claim]
> A prediction rule can fit every noisy training label and still predict almost as well as the best linear predictor.

**Benign overfitting** is the name that [[bartlett2020benign]] give to accurate prediction from a rule that fits noisy training data exactly; [[muthukumar2020harmless]] call the same possibility *harmless interpolation*. The observation was first made for deep networks, which can reach zero training error on noisy data and still generalize. The theorems on this page are about linear regression, where the question can be answered exactly: when does a perfect fit to the training labels leave the prediction on new data close to the best possible? The answer depends on the eigenvalue spectrum of the data covariance. If a few directions carry the signal and a long tail of directions carries almost nothing, the interpolant can put the label noise into the tail and predict through the few directions that matter.

```widget
id: double-descent-least-squares
caption: The limiting [[out-of-sample prediction risk]] of the [[minimum-norm least squares estimator]] on isotropic features against $p/n$, split into variance and squared bias ([[Asymptotic risk of minimum-norm least squares with isotropic features]]). Beyond the interpolation threshold the variance falls as parameters are added, but the squared bias rises because every direction carries signal; the curve is the limit and the dots are a simulation.
```

## The phenomenon

The observation to which the name refers was made on image classifiers. Standard networks trained to zero training error on CIFAR-10 with a fraction of the labels corrupted still predict the clean test set better than chance, and their test error rises with the fraction of corrupted labels towards 90%, the error of random guessing.

![[Deep networks fit corrupted labels and lose accuracy gradually]]

The sharpest theoretical statement is a lower bound for *every* interpolating solution, and a matching upper bound for the best one. Take a linear model with $m$ features and $n$ samples, $m>n$, and require the estimator to satisfy $X\hat\theta = y$ exactly. The fit includes the label noise, so the question is what this costs on a new input. The following result answers it for Gaussian features.

![[The fundamental price of interpolation is of order n over m]]

The lower bound says that interpolation is never free: at least of order $\sigma^2 n/m$ of excess risk remains. The upper bound says that this order is attained by the ideal interpolator. When $m$ grows faster than $n$, the ratio $n/m$ tends to zero, so there are interpolating solutions whose excess risk vanishes; this is the harmless case. If instead $m$ is a fixed multiple of $n$, the lower bound is a positive constant times $\sigma^2$, so a constant factor of overparameterization is not enough. The upper bound is for a benchmark that knows the true coefficient vector; it is not a claim that the minimum-norm interpolator or gradient descent attains it in every model.

A sharp characterization for a specific estimator is due to [[bartlett2020benign]], who study the minimum-norm interpolant and describe benign overfitting as the case in which the noise of the labels can be hidden in many low-variance directions. The rest of this page follows that characterization and the ridge extension of [[tsigler2022benign]].

## The smallest model that shows it

Take $p$-dimensional linear regression with $n$ samples and $p>n$. The labels are $y_i = x_i^\top \beta + \varepsilon_i$, with noise of variance $\sigma^2$, and the estimator is the least squares solution of smallest Euclidean norm. Because it interpolates, the label noise is part of the fit; the question is which directions of the parameter space receive it. Those directions are the eigenvectors of the covariance $\Sigma$.

![[Effective rank of a covariance]]

The covariance has two effective ranks. The first, $r_k$, compares the total variance in the tail after $k$ directions with the largest tail eigenvalue; the second, $s_k$, compares the square of that total variance with the sum of the squared tail eigenvalues. Both are large when the tail contains many directions of comparable size. The characterization of benign overfitting is stated with them.

![[Effective ranks characterize benign overfitting in linear regression]]

The parameter $k^\star$ is the first point at which the tail after $k$ directions has effective rank at least $q n$. The theorem says that three things must happen at once: the total variance $r_0$ must be small compared with $n$; only a fraction $k^\star/n$ of the directions may carry important signal; and the unimportant tail must have effective rank $s_{k^\star}$ large compared with $n$. In that case the variance and the bias both vanish, and the minimum-norm interpolant predicts nearly as well as the best linear predictor. If no such split exists, the excess risk is bounded below by a constant.

The source gives two concrete spectra in its Theorem 6. In an infinite-dimensional space with a fixed covariance, the eigenvalues must decay just slowly enough that their sum converges: a sequence proportional to a power of $k$ with a logarithmic correction is benign exactly when the power is one and the logarithmic correction is just strong enough. In a finite-dimensional space whose dimension grows, a small isotropic component suffices even when the remaining eigenvalues decay rapidly, provided that the number of directions grows faster than $n$ and the isotropic component is not exponentially small.

The isotropic model in the figure is the opposite case. Every direction has the same variance, so there is no long tail of unimportant directions; beyond the interpolation threshold the variance falls, but a bias remains and the limiting risk tends to the risk of predicting zero ([[Asymptotic risk of minimum-norm least squares with isotropic features]]). Benign overfitting needs the separation of scales that the isotropic model lacks.

## Explanations

The explanation is the one built into the theorem. Label noise enters the estimate through every direction, and its effect on prediction is weighted by the variance in that direction. A direction with tiny variance can absorb a large coefficient error with almost no effect on prediction; a direction with large variance is where the signal must be learned. [[bartlett2020benign]] put this as the requirement that the number of low-variance, and hence unimportant, directions significantly exceed the sample size.

Ridge regression makes the split explicit. The first $k$ directions behave like a ridge problem with an extra penalty equal to the total variance of the tail, and they contribute a variance term of order $k/n$; the remaining directions contribute the tail term of the variance bound. [[tsigler2022benign]] prove sharp bounds for this decomposition under a condition on the condition number of the Gram matrix of the tail.

![[Ridge regularization preserves benign overfitting in the tail]]

The bias bound has two parts: the signal that lies in the tail and is therefore not learned, and a shrunken version of the signal in the first $k$ directions, shrunk as in ridge regression with penalty $\lambda+\sum_{i>k}\nu_i$. The variance bound is the classical $k/n$ term plus a tail term. When the tail has high effective rank, the tail term of the variance bound is small; the first $k$ directions are shrunk the more, the larger the total tail variance $\sum_{i>k}\nu_i$. In the source's reading, the unused tail acts as additional regularization on the directions that are estimated.

[[muthukumar2020harmless]] give a different picture for regularly spaced Fourier features. There, high-frequency features are exact aliases of low-frequency ones on the training points, so a minimum-norm fit can spread the label noise over many aliases without changing its predictions on the sample. The same spreading attenuates the true low-frequency signal, which the source calls signal bleed. The two effects are the price of using the aliases for the noise: enough aliases make the noise harmless, but they can also take signal away from the directions that carry it.

## How robust is it?

For Gaussian features, the lower bound of [[muthukumar2020harmless]] holds for every interpolating solution, not only the minimum-norm one, so the price of interpolation is not an artifact of a particular selection rule. The matching upper bound is proved for Gaussian features, and for independent sub-Gaussian features in the second part of their Corollary 2. The ideal interpolator in that bound is a benchmark, not an algorithm.

The characterization of [[bartlett2020benign]] assumes that the coordinates of the whitened inputs are independent. [[tsigler2022benign]] remove that assumption: they replace it with an explicit condition on the condition number of the Gram matrix of the tail, and their bounds cover nonzero ridge penalties. Their abstract names kernel regression as an example of the more general setting. Under the additional assumptions of independent coordinates and a prior on the signs of the signal, and with the split chosen as in their theorem, the same paper gives sufficient conditions for the optimal ridge penalty to be negative: small noise, a small signal in the tail, and an abrupt jump in the effective rank. The authors say that these conditions are not known to be necessary.

For deep networks the evidence is the phenomenon itself, not a theorem of the kind above. [[bartlett2020benign]] explain that their assumptions do not apply to the neural tangent kernel regime, because the covariates there are not a linearly transformed vector with independent components. They say that their results are not directly applicable to deep networks and that extending them to that setting is an important open problem.

## What is not understood

The main gap is the one that motivated the question: networks that learn their features. The theorems on this page concern linear regression with fixed features, or features that are random and frozen. [[bartlett2020benign]] list several further directions: a conditional mean that is not linear in the input, covariates that are not a linearly transformed vector with independent components, losses other than squared error, and interpolating estimators other than the minimum-norm one. They also ask how the ideas extend to nonlinearly parameterized function classes.

For ridge regression, [[tsigler2022benign]] leave open whether their sufficient conditions for negative regularization are also necessary. And the upper bound of [[muthukumar2020harmless]] is for the ideal interpolator; the minimum-norm interpolator need not attain it, as their Fourier analysis of signal bleed shows. For models other than their sparse linear model, which practical interpolator attains the fundamental price is not settled by these results; in the sparse model a two-step hybrid interpolator whose first step is order-optimal does attain it (Proposition 1 and Corollary 5).

## See also

- [[Double descent]] — the peak at the interpolation threshold, of which benign overfitting is the favourable side.
- [[Effective ridge regularization]] — how the unused directions of an overparameterized model regularize the rest.
- [[Interpolation]] — fitting the training data exactly, noise included.
- [[Minimum-norm interpolation]] — the interpolant that gradient descent finds from zero initialization.
- [[Overparameterization]] — having more parameters than training examples.
- [[Random features model]] — a model with fixed nonlinear features that can show the same behaviour.
