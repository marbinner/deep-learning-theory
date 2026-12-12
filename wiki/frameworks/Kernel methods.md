---
type: framework
summary: "Reproducing kernel Hilbert spaces and kernel ridge regression, the language of the lazy regime."
aliases: [Kernel machines]
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> A kernel turns a space of functions into a space of vectors, and a penalty on that space into a spectrum: kernel methods reduce the question "how well does this learner generalize" to two computable objects, the eigenvalues of the kernel against the data distribution and the expansion of the target in its eigenfunctions.

**Kernel methods** is the framework of [[Reproducing kernel Hilbert spaces|reproducing kernel Hilbert spaces]] and of the estimators built on them, above all [[Kernel ridge regression (definition)|kernel ridge regression]]. Its statements are of a kind of their own. They are not worst-case bounds that hold for every distribution in a class, and they are not simulations either: they are **exact formulas for a typical case**, in which the risk of the estimator is written as a function of the spectrum of the kernel and of the alignment of the target with that spectrum, valid in a limit in which the sample size and the number of eigenmodes both grow. The kernel is fixed before any data are seen, so what such a statement can say is what a *fixed* space of functions can and cannot learn, and how much of it a finite sample recovers. That is why the framework is the language of the [[Lazy and rich regimes|lazy regime]], where a wide network trained by gradient descent has exactly this form ([[Neural tangent kernel]]), and why its limits are the questions of [[Limitations of the kernel regime]].

## The idea

A kernel is a symmetric positive semi-definite function $K(x, x')$ of two inputs. It has two readings, and the framework uses both. The first is geometric: $K$ is an inner product, $K(x, x') = \langle \Phi(x), \Phi(x') \rangle$, of the inputs in a space $\mathcal{H}$ that may be infinite dimensional, and $\mathcal{H}$ is a Hilbert space of functions in which evaluation at a point is a continuous operation — the reproducing property. The second is spectral, and it is the one that produces results. By Mercer's theorem the kernel decomposes against the marginal distribution of the inputs into eigenvalues and eigenfunctions,

$$K(x, x') = \sum_i \nu_i \, e_i(x) \, e_i(x'),$$

with the $e_i$ orthonormal under that distribution and the $\nu_i$ in decreasing order. Writing $z(x)$ for the vector of the eigenfunctions scaled by the square roots of the eigenvalues, $K(x, x') = \langle z(x), z(x') \rangle$, and the feature space becomes a weighted space of coordinates. **Kernel ridge regression is then ordinary ridge regression in those coordinates**, and its solution is a combination of the kernel evaluated at the training inputs by the representer theorem, so an infinite-dimensional problem collapses to $n$ numbers at any sample size.

Two consequences make the framework computable. First, the risk of the fit depends on the kernel and on the target only through the eigenvalues $\nu_i$ and the expansion coefficients of the target in the $e_i$: the target's power in each mode and the spectrum's mass in each mode are all that enter. Second, the penalty traces a path of fits indexed by one number, the regularization path, whose two ends are the interpolating minimum-norm fit and the heavily penalized fit that ignores the data; [[Kernel ridge regression (definition)|the definition]] gives the path in closed form. Everything below is a statement about where on that path a learner sits, and about what the spectrum costs it.

> [!notation]
> - $\Phi$ — the feature map of a kernel: $\Phi(x)$ is the image of the input $x$ in the space the kernel is an inner product on, so that $K(x, x') = \langle \Phi(x), \Phi(x') \rangle$.
> - $e_i$ — the $i$-th eigenfunction of the kernel with respect to the marginal distribution of the inputs, in the Mercer decomposition, orthonormal under that distribution. The sources write the eigenfunctions with the letters they use for other things — `\phi_{i}` in [[zhou2023agnostic]] and in [[canatar2021spectral]] — and this page writes $e_i$, because the activation function is $\varphi$ in this wiki.
> - $z(x)$ — the feature vector of the kernel at the input $x$: the eigenfunctions of the kernel with respect to the marginal of the inputs, scaled by the square roots of the eigenvalues, so that $K(x, x') = \langle z(x), z(x') \rangle$. The sources write this vector `\psi(x)`.

The framework's own limit enters here. The closed-form risk formulas that the results below use are derived under the [[Gaussian design ansatz]]: the feature vector $z(x)$ is Gaussian, or replacing it by a Gaussian one leaves the expected risk unchanged. The answers are then formulas in the spectrum alone, and the answers depend on the design only through it.

## A worked example

The smallest case in which the whole machinery runs is the one [[canatar2021spectral]] solve by the replica method: a white band-limited spectrum, in which a finite number of modes carry the same eigenvalue and the rest carry none, with linear regression on isotropic inputs the special case in which that number is the input dimension. There the risk has a closed form in the ratio of samples to modes, and it shows every phenomenon the framework is used for.

- **The interpolation threshold.** With no noise the error falls steadily; with noise it diverges exactly where the sample size reaches the number of modes, because the fit then interpolates the noisy labels exactly. Beyond that point the error falls again, as the noise is averaged over more modes.
- **The optimal penalty.** With noise present there is a ridge penalty that minimizes the error at every sample size, and it is the noise variance itself; the paper shows the non-monotonicity is mitigated by increasing the implicit or explicit regularization, and that a large enough penalty removes the peak. [[Optimal ridge regression is monotone in the model size]] is the same mitigation for a linear model trained on a random projection of isotropic Gaussian inputs, where the risk with the penalty tuned is monotone in the model size.
- **Non-monotonicity has a boundary.** The error is non-monotonic in the sample size when the noise exceeds an explicit function of the penalty, and the paper draws that inequality as the phase boundary between monotonic and non-monotonic curves, with the double-descent peak occupying part of the non-monotonic region: double descent is a region of the plane of noise and penalty, not a universal feature of overparameterization.

The formula and its three phenomena are the content of [[canatar2021spectral]], and the same paper's general formula, for any kernel and any data distribution, is what makes the three above instances of one thing. Its second ingredient is the ordering of the modes: the normalized error of a mode is ordered by its eigenvalue, so the modes with large eigenvalues are learned first as the sample size grows. That is [[Spectral bias|spectral bias]] in the language of this framework, and it is the reason the target's *alignment* with the spectrum — how much of its power sits in the top modes — decides how many samples the task needs.

The second worked example is the one [[zhou2023agnostic]] give, and it is the same computation read the other way. Instead of asking how good the interpolating fit is in absolute terms, it asks how much worse it is than the best fit on the regularization path: the ratio of the two risks. That ratio, as the omniscient risk estimate predicts it, turns out to be bounded by a quantity computed from the spectrum and the sample size alone, with no reference to the target at all.

![[The cost of overfitting is bounded by the overfitting coefficient]]

The bound is the overfitting coefficient, and it is bounded by the [[Effective rank of a covariance|effective ranks]] of the kernel's spectrum — the same two ranks [[Effective ranks characterize benign overfitting in linear regression]] use for the covariance of the inputs.

![[Effective ranks bound the cost of overfitting in kernel ridge regression]]

The two ranks say how much of the spectrum's mass sits in the tail beyond an index $k$ and how evenly it is spread there. When a small fraction of the modes carries the signal and the tail is long and flat, the tail absorbs the noise of the labels at almost no cost, the ridgeless fit is nearly as good as the tuned one, and overfitting is benign. The condition is also necessary.

![[Effective ranks characterize the cost of overfitting in kernel ridge regression]]

## What it has explained

**What interpolating does to the risk.** The framework's clearest result is that the harm of fitting the noise is a property of the spectrum, and can be computed. Overfitting separates into three classes by the limit of the index over the first effective rank along the spectrum, and the class decides the limit of the risk ratio.

![[Benign, tempered and catastrophic overfitting are separated by the effective ranks]]

This is the resolution, which [[zhou2023agnostic]] state as such, of the open problem left by the observation that interpolating fits come in a benign, a tempered and a catastrophic variety. It also says when the flat part of a [[Double descent|double descent]] curve comes from: when the effective ranks are large the risk curve is flat once the signal is fitted, and the curve descends instead of turning up.

**What a kernel can learn, and what it cannot.** On the sphere a rotationally invariant kernel acts on each degree of spherical harmonic by one eigenvalue, so with $n$ samples any such kernel method resolves the target only up to the degree the sample size allows, and the rest of the target stays in the error; that error is a bound on the accuracy of every kernel method in this class at the given sample size, and kernel ridge regression attains it.

![[Kernel methods need polynomially many samples in the degree of the target]]

![[Kernel ridge regression attains the lower bound of kernel methods]]

Against a target that a trained network learns from a sample size of order $d \log d$, this is the separation measured in [[Limitations of the kernel regime]]: the framework says exactly how far a fixed space of functions is from a trained one, and the distance is a power of the dimension.

**What a wide network is.** The framework is what a network becomes in the [[Lazy and rich regimes|lazy regime]]: its output follows kernel gradient descent with the [[Neural tangent kernel (definition)|neural tangent kernel]] fixed by the architecture and the initialization, and at convergence its mean prediction is the kernel regression predictor of this framework. [[The average random-features predictor is the kernel-ridge predictor with an effective ridge]] is the bridge from a finite feature count to the kernel: the average random-features predictor *is* a kernel predictor, with a penalty larger than the nominal one, up to an error that falls with the number of features.

**Where the error goes.** The bias–variance split of [[Bias-variance decomposition]] is computed mode by mode in this framework: the bias of the average estimator is the part of the target the fit has not reached, and the variance is the part it has fitted to the noise. Both are sums over modes weighted by the eigenvalues.

## Where it stops working

- **The features do not move.** The kernel is fixed before the sample is seen, so everything above is a statement about a fixed space of functions. A trained network changes its representation, and no result of this framework says what that buys; [[Limitations of the kernel regime]] is the page that measures the difference, and it does so by exhibiting a target the two separate on.
- **The risk formulas are typical-case, not proved.** The closed-form risks the results above rest on are derived under the [[Gaussian design ansatz]] and, for the replica calculation of [[canatar2021spectral]], under a replica-symmetric ansatz as well. [[zhou2023agnostic]] is explicit that its risk estimate is written with an approximate sign, which it makes an equivalence only in a limit in which the sample size and the number of eigenmodes in a given eigenvalue range both grow proportionally; the theorems are proved about that estimate. The results here are therefore marked `heuristic` where they are of this kind, and the finite-sample risk is not given.
- **The spectrum has to be known.** Every formula is a function of the eigenvalues of the kernel against the data distribution and of the target's expansion in its eigenfunctions. Both must be computed, and [[canatar2021spectral]] name the eigendecomposition of the kernel on the full data set as a cost of their own theory. In practice one has an empirical kernel matrix, not the operator.
- **The kernel is not chosen by the theory.** The formulas say what a given kernel does; they do not say which kernel to use, and they take the kernel as given before the data. Choosing it is model selection, which is outside this framework.
- **Squared loss and regression.** The statements above are for the [[Squared loss]] and for estimators that minimize it or a ridge penalty on it. Classification, discrete labels and other losses change the estimator and the analysis; [[zhou2023agnostic]] name the kernel support vector machine as a setting their theory does not cover.
- **A finite width is a different model.** At a finite number of features the estimator is the [[Random features model]], whose risk has its own curve and its own peak at the threshold where the feature count reaches the sample count. The kernel is its limit, and the results of this framework do not transfer to the finite case; [[Asymptotic test error of random features ridge regression]] is the exact result on the other side of that limit.

## See also

- [[Kernel ridge regression]] is the estimator this framework is built around, and [[Reproducing kernel Hilbert spaces]] the space it lives in.
- [[Neural tangent kernel]] is the kernel of a wide network, the case in which this framework describes training rather than an estimator.
- [[Random matrix theory]] is the framework that gives exact risks when the design itself is random; the two overlap on the effective ranks and on the interpolation threshold.
- [[Limitations of the kernel regime]] says what a trained network gains beyond this framework.