---
type: concept
summary: What theory says about performance on data unlike the training set.
home: "[[Generalization]]"
prerequisites: []
frameworks: ["[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]", "[[Random features model]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In linear regression under a Gaussian covariate shift, the expected squared error on a test input is the noise variance divided by the excess sample count $n-d-1$, times the trace of the test covariance in the inverse training covariance, which measures how much variance the test distribution puts into the directions of the input that the training data estimate badly.

**Distribution shift** is the difference between the distribution of the data a model is trained on and the distribution of the data it meets when it is used. Most guarantees of learning theory begin from the equality of the two: [[training set drawn independently from the data distribution|the training examples are drawn independently from the data distribution]], and the test error is used as an estimate of the risk under that distribution. [[tripuraneni2021covariate]] state that this equality is what almost all guarantees of machine learning rest on, and [[recht2019imagenet]] measure what happens to image classifiers when it fails; [[tripuraneni2021covariate]] reproduce the measurements of Recht et al. (2019) and Taori et al. (2020) beside its own model's prediction (Section 5.4, Figure 2b).

This page is about the case that has an exact theory, **covariate shift**: the inputs are distributed differently in training and in test, while the conditional distribution of the label given the input is the same for both. The theory here says which shifts hurt and by how much in a solvable model, and what happens as the model grows. It is not a theory of deep networks: the theorems are about Gaussian inputs, a linear target and random features with a fixed first layer. The measurements on image classifiers are a separate record, and [[tripuraneni2021covariate]] compares its prediction with them.

## Intuition

The training data fix a model in some directions of the input space and barely constrain it in others. In linear regression, the coefficient in the direction of an eigenvector $v_i$ of the training covariance is estimated with a variance that grows as the corresponding eigenvalue $\kappa_i$ falls, about $\sigma^2/(n\kappa_i)$ with $n$ samples, where $\sigma^2$ is the noise variance. The test error sums these errors, each weighted by how much variance the test distribution gives that direction, which is its [[Easier and harder covariate shifts|overlap coefficient]] $r_i$. This is what the trace in the linear-regression formula of [[tripuraneni2021covariate]] adds up.

A shift that moves test variance into directions with small training eigenvalues therefore costs more than one that moves it into directions with large ones. [[Easier and harder covariate shifts]] turns this into an order that does not mention a model: two test covariances are compared by the ratio of the variance that they give each eigendirection, and a shift is harder when that ratio moves with the eigenvalue. In the solvable model the harder of two comparable shifts has the larger bias, by the theorem of the next section.

## The smallest model that shows it

Linear regression on Gaussian inputs is the smallest model in which the effect is computed exactly. Fix the training covariance and the test covariance, fit the coefficients by least squares, and the expected squared error on a test input has a closed form.

![[Test error of linear regression under covariate shift is set by the trace of the test covariance times the inverse of the training covariance]]

Three things follow from the formula of [[tripuraneni2021covariate]]. The shift enters only through $\operatorname{tr}(\Sigma_{\mathrm{test}}\Sigma^{-1})$, so a shift that leaves the test covariance equal to the training one gives the usual risk of least squares, $\sigma^2 d/(n-d-1)$, and any other shift multiplies the error by $\operatorname{tr}(\Sigma_{\mathrm{test}}\Sigma^{-1})/d$. The target does not appear at all: with more samples than parameters least squares is unbiased, so the whole error is variance, and a covariate shift does not add a bias to this estimator. And the formula needs $n > d + 1$; with more parameters than samples the fit is not unique, which is where the random features model takes over.

The formula is a statement about one model and one estimator, and it is exact for every pair of covariances and every sample size above $d+1$. The formula orders two shifts by the single number $\operatorname{tr}(\Sigma_{\mathrm{test}}\Sigma^{-1})$; the order of the next section orders the pairs it compares without computing the trace, from the joint spectral distribution of the two covariances — the training eigenvalues $\kappa_i$ together with the overlap coefficients $r_i$ of the test covariance in the training eigendirections — and not from the spectra of the two distributions individually.

## Formal statement

The model in which the theory is developed is the random features model, a two-layer network whose first layer is drawn once and fixed, and whose output coefficients are fitted.

![[Random features model (definition)]]

The shift is a relation between the training and test input distributions, and it is defined first.

![[Covariate shift]]

The order on shifts is the second definition. It is stated for the limiting spectrum of the covariances, which is what the asymptotic results see.

![[Easier and harder covariate shifts]]

With these definitions, the source proves three things about the model, in the limit where the number of samples, the input dimension and the number of features grow in proportion. The theorems hold for Gaussian covariates, for a linear target whose coefficient vector is isotropic, and, where two shifts are compared, for covariances of equal average eigenvalue.

![[A harder covariate shift increases the bias and the test error of random feature regression]]

The next statement compares the errors of models of different sizes on one pair of test distributions: as the number of features varies, the points lie on a line whose slope does not depend on the model size.

![[Out-of-distribution error of ridgeless random features is linear in in-distribution error]]

The third is the same comparison read as a statement about robustness: the gap between the hard and the easy distribution shrinks as features are added.

![[The gap between shifted and unshifted error shrinks as random features are added]]

## Evidence and limits

A new test set built by repeating the collection procedures of a benchmark is a small distribution shift on this page's reading, and [[recht2019imagenet]] measure what it costs image classifiers; the new ImageNet test set they built is [[ImageNet-V2]].

![[New test sets from the same source cost CIFAR-10 and ImageNet classifiers accuracy]]

The accuracy drops of the two benchmarks are 3% to 15% on CIFAR-10 and 11% to 14% on ImageNet, and the relation between the accuracies on the original and the new test sets has slope greater than one, about 1.7 and 1.1. [[recht2019imagenet]] argue that the drops are not explained by adaptive overfitting to the original test set, because the later models do not show diminishing returns, and attribute them mainly to a distribution gap between the original and the replicated data distributions. Section 5.4 of [[tripuraneni2021covariate]] compares its prediction with two shifted ImageNet test sets reproduced from the empirical studies it cites, where the slope is above one for the harder shift and below one for the easier shift (Figure 2b); on this page's reading, the slope above one that [[recht2019imagenet]] measures is the shape the model's prediction has for a harder shift.

What the theory does not cover is the case of a deep network trained by gradient descent. The exact results are for random features with a fixed first layer and a linear target, and [[tripuraneni2021covariate]] present them as an explanation of behaviour that has been observed in realistic models rather than as theorems about them. The source's conclusion puts the point as a suggestion that the phenomena are not specific to deep learning.

There are three further limits, each stated by [[tripuraneni2021covariate]].

- The order on shifts is a sufficient condition and not a complete one. Shifts whose overlap coefficients are not monotone can be ordered one way by one model and the other way by another, and Section 7.1 of [[tripuraneni2021covariate]] gives such a pair.
- The label noise has to be small for the comparison of total errors. Above the threshold $\omega$ of [[A harder covariate shift increases the bias and the test error of random feature regression|the theorem on harder shifts]] an easier shift can have a larger error than a harder one, because its variance grows faster (Section 7.2).
- The linear relation is exact only in the limit without a ridge penalty, and it is clearly violated when the model has fewer features than samples (Section 7.4).

The empirical study has limits of its own. It covers two image-classification benchmarks and a broad range of models — convolutional networks, random-feature models and Fisher vectors — and no other modality. Its new test sets are a second attempt at the same data collection, and [[recht2019imagenet]] report that replicating the original test set distributions was hard (Section 3.2); it separates the adaptivity gap from the distribution gap only indirectly, and notes that testing for one further form of adaptive overfitting—in which any test-set adaptivity gives every model a roughly constant accuracy drop—would likely need a test set that is truly i.i.d. and not the result of a separate data collection effort (Section 5.1). The linear relationship is what the paper measures, and the difficulty model of its Section 5.3 is offered as a plausible account that "should not be seen as the true explanation".

## Relation to other ideas

A covariate shift is one kind of distribution shift. [[Covariate shift]] fixes the conditional distribution of the label given the input, so a shift in which that conditional law changes as well is a different problem, and the results on this page do not apply to it. [[tripuraneni2021covariate]] also distinguish the shifts studied here from adversarial examples, which they say require explicit poisoning attacks, whereas the shifts studied here can result from mild corruptions or unintended changes in data-acquisition procedures.

The theorems on this page are about the error on a distribution other than the training one. [[recht2019imagenet]] names data augmentation as one technique that may close some of the accuracy gap if the change from the original to its new test sets can be characterized accurately (Section 7, "Learning More Robust Models"); [[Data augmentation theory]] covers augmentation as approximate invariance and as regularization.

The two results about model size connect a shift to [[Overparameterization]]: in the model of [[tripuraneni2021covariate]] the difference between the errors on the two distributions, harder minus easier, does not increase as features are added. Whether the same holds for a deep network is not what these theorems say; the measurements cited here are on image classifiers and are not derived from the model.

> [!open]
> What sets the slope of the line between in-distribution and out-of-distribution error in a deep network, and whether a covariate shift of the inputs is the right model for the shifts that natural data undergo, are not answered by the results on this page.