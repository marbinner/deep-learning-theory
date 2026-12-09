---
type: framework
summary: "Spectra of large random matrices, the tool behind exact results for kernels, Hessians and overparameterized regression."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> A random matrix with enough independent entries has a spectrum that concentrates on a deterministic law as its size grows, and that law can be computed; quantities built from the matrix and from a fixed signal then have limits of their own, which is how exact risk formulas and exact Hessian spectra are obtained.

**Random matrix theory** is the study of the spectra of matrices whose entries are random, and of the quantities built from them. Its statements are not worst-case bounds over a class of problems but typical-case formulas: an exact limit, as the size of the matrix grows, of the eigenvalue distribution of the matrix and of functionals of it. The matrix stands for an object of a learning problem — the covariance of the inputs, the kernel of a network, the Hessian of a loss — and the limit turns a random quantity into a deterministic one that can be computed. The results that this wiki quotes from it are of two kinds: the spectrum of the matrix itself, which concentrates on a law that depends only on the aspect ratio of its size, and the risk of an estimator built from the matrix and a signal, which concentrates on a formula of that ratio and of the alignment between the signal and the matrix.

```widget
id: double-descent-least-squares
caption: The risk of the [[minimum-norm least squares estimator]] against the number of parameters per sample, for noise of variance one. The curve is the limit in [[Asymptotic risk of minimum-norm least squares with isotropic features]], a formula of random matrix theory: the risk depends on the design only through its spectrum. The dots are a simulation at finite $n$, which computes the [[out-of-sample prediction risk]] in closed form given the inputs and averages over draws of the inputs; they approach the curve as $n$ grows.
```

## The idea

A matrix of $n$ rows and $p$ independent columns, each entry of mean zero and variance one, has an empirical spectrum that, as $n$ and $p$ grow together with $p/n \to \gamma$, converges to a deterministic law: the [[Marchenko-Pastur law]]. Its support is the interval from $(1 - \sqrt{\gamma})^2$ to $(1 + \sqrt{\gamma})^2$ for the eigenvalues of the sample covariance $X^\top X / n$, and the lower edge reaches zero exactly at $\gamma = 1$. The law depends on the aspect ratio alone: the entries may be Gaussian or not, and the spectrum forgets the distribution of the entries, retaining only their first two moments.

A signal breaks the law. A covariance with a few large eigenvalues among the rest — a low-rank teacher, a label with structure — produces eigenvalues that leave the support of the law and sit apart from it, at a distance that depends on the size of the signal eigenvalue relative to the noise. This is the spiked model, and the transition at which a signal eigenvalue leaves the bulk is a phase transition of the spectrum: below a critical signal-to-noise ratio the signal is invisible in the spectrum, above it the signal eigenvalue separates and its eigenvector aligns with the true direction. [[lampinen2019analytic]] use exactly this to say when a teacher mode is imprinted on the training data, with the critical signal-to-noise ratio $\mathcal{A}^{1/4}$ of that page.

The third ingredient is concentration. The eigenvalues of the random matrix are random, but quantities that average over them — the trace of a function of the matrix, the risk of an estimator built from it — concentrate on their mean as the size grows, so that the limit of the quantity is a deterministic formula of the limiting spectrum and of the signal. This is what turns a random estimator into a formula: the risk of the estimator stops being a random variable and becomes a function of $\gamma$, of the noise variance and of the alignment between the signal and the eigenvectors of the matrix.

## A worked example

Least squares is the smallest setting in which the whole story runs through. The training inputs form a matrix $X$ with $n$ rows and $p$ columns, the labels are a linear function of the inputs plus noise, and the estimator is the [[minimum-norm least squares estimator]]. Its [[out-of-sample prediction risk]] splits into a squared bias and a variance, and both are traces of functions of $X^\top X$ and of the alignment of the true coefficient vector with its eigenvectors. In the proportional limit $p/n \to \gamma$, with isotropic features and a well-specified linear target, the risk has the limit

$$R \to \begin{cases} \sigma^2 \dfrac{\gamma}{1-\gamma} & \text{for } \gamma < 1, \\[2ex] r^2 \left(1 - \dfrac{1}{\gamma}\right) + \sigma^2 \dfrac{1}{\gamma - 1} & \text{for } \gamma > 1, \end{cases}$$

which is the statement of [[Asymptotic risk of minimum-norm least squares with isotropic features]], from [[hastie2022surprises]]. Every ingredient is a random matrix ingredient. Below the threshold the risk is pure variance, and it diverges as $\gamma \to 1$ because the lower edge of the spectrum reaches zero there: a square design matrix is almost singular, and the unique fit amplifies the label noise. Above the threshold a bias appears — only an $n$-dimensional projection of the true coefficient vector is determined by the data — and the variance falls as $\gamma$ grows, because the fit to the noise is spread over more directions. The curve in the figure is this formula, and its two terms are the two random matrix effects: the spectrum of $X$, and the alignment of the signal with its eigenvectors.

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

The same machinery, with the signal moved into a random feature map, gives the random features model: the test error of ridge regression on $m$ random features of $d$-dimensional inputs, in the limit where $m$, $n$ and $d$ grow in proportion, is the formula of [[Asymptotic test error of random features ridge regression]], from [[mei2022generalization]]. The first layer is random and is not trained, so the features are a random matrix and the analysis is the same one, with the activation's moments in place of the covariance's eigenvalues.

![[Asymptotic test error of random features ridge regression]]

## What it has explained

**Double descent.** The peak of the risk at the interpolation threshold and the second descent beyond it are consequences of the spectrum: the lower edge of the sample covariance reaches zero at $\gamma = 1$, and beyond it the variance of the minimum-norm fit falls as the noise is spread over more directions. [[hastie2022surprises]] derive the whole curve for least squares; [[mei2022generalization]] derive it for random features ridge regression, and add that both the bias and the variance peak at the threshold there, so that the peak is not only a variance effect.

**Benign overfitting.** The minimum-norm interpolant fits the noisy labels exactly, yet its risk can stay close to the best possible. [[bartlett2020benign]] characterize when this happens for linear regression, in terms of two [[Effective rank of a covariance|effective ranks]] of the data covariance: the spectrum has to separate, with the unimportant directions carrying little variance and enough of them to absorb the noise. The condition is a condition on the spectrum of the covariance, which is a random matrix object.

**Deep linear networks.** [[lampinen2019analytic]] combine the exact learning dynamics of a deep linear network with a random matrix analysis of the noisy training data: the singular values of the data are those of a low-rank teacher plus noise, so a teacher mode is imprinted on the data only above a critical signal-to-noise ratio, and the test error falls while the learned modes approach their optimal strengths and rises once the student fits the noise. The singular values of the noise are spread over the interval between $1 - \sqrt{\mathcal{A}}$ and $1 + \sqrt{\mathcal{A}}$, the Marchenko-Pastur interval of that page.

**The Hessian.** The curvature of the loss has a spectrum of its own, and random matrix theory describes it in the infinite-width limit. [[jacot2019asymptotic]] show that the Hessian of a wide network splits into a positive semi-definite part whose eigenvalues are the weighted kernel principal components of the data with respect to the neural tangent kernel, and a residual part that vanishes at convergence, and that the two parts are asymptotically orthogonal, so their spectra add. At finite width the spectrum is measured rather than derived: [[papyan2018full]] approximate the Hessian spectrum of VGG11 on MNIST and CIFAR10 with Lanczos methods and find a bulk with a few outliers, whose number is approximately the number of classes, and report that the tail of one component follows a power law rather than a Marchenko-Pastur law.

**Optimal regularization.** The peak at the interpolation threshold belongs to the unregularized estimator. [[nakkiran2021optimal]] prove that with the penalty tuned optimally the expected risk of ridge regression is monotone in the model size for linear models that regress on a random projection of isotropic Gaussian inputs, so adding parameters never hurts; the monotonicity is a property of the tuned penalty, not of the spectrum alone.

## Where it stops working

- **The limit is proportional.** The exact formulas hold as the sizes grow together with their ratios converging; a fixed finite size has no spectrum limit, and the finite-size corrections are not given by the same formulas. The sources state their results as limits, and [[hastie2022surprises]] also prove non-asymptotic approximations with error bounds, but the clean curve is the limit.
- **Independence and isotropy.** The laws assume independent entries, or a covariance with a spiked structure around an isotropic bulk. A covariance whose eigenvalues vary smoothly over many scales, or inputs with correlations that the aspect ratio does not capture, is outside the clean formulas; the risk then also depends on how the signal aligns with the eigenvectors, and the curve is no longer a function of $\gamma$ alone.
- **No feature learning.** Every statement above has fixed features: the inputs are observed, or the first layer is random and untrained. When the representation itself is learned, the matrix is no longer a fixed random matrix, and the analysis of this page does not apply; the lazy regime is the setting in which a network is approximated by one of these models, and beyond it the question is open.
- **Finite width.** The Hessian results of [[jacot2019asymptotic]] are limits of infinite width, taken sequentially; the experiments of [[papyan2018full]] are finite-width measurements, and the tail of their spectra is not a classical random matrix law. Neither page proves that a trained finite network has the limiting spectrum.
- **Squared loss and linear models.** The exact risk formulas are for squared error on linear or random features models. Classification, discrete labels and a non-quadratic loss change the estimator and the analysis, and the results of this page say nothing about them.

## See also

- [[High-dimensional asymptotics]] for the proportional limit that these formulas assume.
- [[Linear regression]] and [[Random features model]] for the models in which the exact risk is computed.
- [[Double descent]], [[Benign overfitting]] and [[Hessian spectrum]] for the phenomena the framework explains.
- [[Marchenko-Pastur law]] for the spectral law itself, once it is written.

> [!notation]
> - $\mathcal{A}$ — the aspect ratio of the output to the input dimension in the deep linear network of [[Test error in a deep linear network falls and then rises as the modes of the data are learned]].
