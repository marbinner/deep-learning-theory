---
type: model
summary: "Regression in a fixed feature space of infinite dimension."
home: "[[Model systems]]"
prerequisites: ["[[Ridge estimator]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
explains: []
review: draft
---

> [!claim]
> Kernel ridge regression is ridge regression in the reproducing kernel Hilbert space of a kernel: it minimizes the squared error over the training sample plus the RKHS norm, and by the representer theorem its solution is an $n$-dimensional linear problem, so it is exactly solvable at any sample size.

> [!notation]
> - $\Phi$ — the feature map of the kernel: $\Phi(x)$ is the kernel function $K(x, \cdot)$, seen as an element of $\mathcal{H}$.

**Kernel ridge regression** (KRR) is [[Ridge estimator|ridge regression]] in the feature space of a positive semi-definite kernel $K$ rather than in the coordinates of the inputs. The penalty is the squared norm in the reproducing kernel Hilbert space $\mathcal{H}$ of $K$, and the fit is a combination of the kernel evaluated at the training inputs. The feature space can be infinite dimensional, yet the minimization collapses to $n$ coefficients by the representer theorem, so the estimator has a closed-form solution at any sample size.

## Definition

![[Kernel ridge regression (definition)]]

The solution is the ridge estimator of the kernel feature map in the wiki's notation: with $\Phi$ the feature map declared above, the fit is $\hat\theta_\lambda$ of [[Ridge estimator]] applied to the Gram matrix $K(X, X)$, which is the source's kernel matrix and which the source writes as `H`. Every statement below is about this estimator, which the source of the definition states in its Section 3.2.

## Why theory uses it

- **It is the wide limit of a network, exactly.** As the number of features of the [[Random features model (definition)|random features model]] grows, ridge regression on its features converges to kernel ridge regression with the kernel that the feature inner products converge to, and the same holds for the neural tangent kernel of a wide network ([[ghorbani2021linearized]], Section 3; [[mei2022generalization]], Section 5.2.2).
- **It is exactly solvable at every sample size.** The estimator is linear in the labels and its prediction depends on the data only through the $n \times n$ Gram matrix, and the source gives the closed-form solution and the prediction function from it (Section 3.2); Theorem 4 then computes the test error from that solution.
- **What it cannot learn is measured.** A kernel method does not move its features: the fit lives in a space fixed before the data are seen. What such a method cannot learn, against a trained network, is the subject of [[Limitations of the kernel regime]], and the measurement there is a statement about this estimator.
- **Its spectrum organizes the error.** On the sphere a rotationally invariant kernel acts on each degree of spherical harmonic by one eigenvalue (the paper writes it as `\xi_{d,k}`), and Theorems 3 and 4 split the error into the degrees of the target. This is the basis of the two theorems below.

## What it reproduces

**It attains the lower bound of every kernel method.** The source's two theorems sandwich the error of this estimator between two quantities that coincide. The lower bound says that no kernel method's error falls below the approximation error of regression on polynomials of the degree the sample size allows; the upper bound says that kernel ridge regression reaches that error, for every penalty below an explicit threshold.

Together they say that at a sample size below a power of the input dimension, the error of the best kernel fit is, up to a term that vanishes with the dimension, the squared norm of the part of the target above that power's degree, and that kernel ridge regression is a method that attains it. The threshold on the penalty is $d^k$ times the smallest eigenvalue of the kernel on the harmonics of degree at most $k$, which for a kernel converging to a limit is bounded away from zero as long as the derivatives of that limit at zero are positive for every degree up to $k$ (Remark 3.1 of the source).

![[Kernel methods need polynomially many samples in the degree of the target]]

![[Kernel ridge regression attains the lower bound of kernel methods]]

**It is the wide limit of the random features model.** The asymptotic test error of random features ridge regression has an exact limit when the number of features, the number of samples and the input dimension grow together, and that limit reproduces all the qualitative features of the double descent curve ([[mei2022generalization]], Section 1). As the number of features grows past any constant times the dimension, the limit approaches the kernel regime; the source of that result proves the limit and notes, citing [[ghorbani2021linearized]], that random features methods can only learn linear functions for `N = O_d(d^{2-\delta})` features ([[mei2022generalization]], Section 5.2.2), where `N` is the number of features.

![[Asymptotic test error of random features ridge regression]]

**It separates the kernel regime from a trained network.** On a single-neuron target, gradient descent on a one-neuron network reaches an error of order $(d \log d)/n$ once the sample size is above `C d \log d` for a constant `C`, while every rotationally invariant kernel method, kernel ridge regression included, stays bounded away from zero when the sample size lies between two successive powers of the input dimension, `d^{k+\delta} \le n \le d^{k+1-\delta}`. The two theorems of the source give both sides, and the network side is the result the source reports from Mei, Bai and Montanari (2016) ([[A single-neuron target that a linearized network cannot learn without many samples]]). The separation covers every rotationally invariant kernel, and the source states that the neural tangent kernel of a fully connected network with Gaussian initialization is one ([[ghorbani2021linearized]], Section 3).

## What it leaves out

- **The features do not move.** The fit lives in a space that the data never change: the kernel is fixed before the sample is seen, and the solution is a combination of the kernel evaluated at the training inputs. What a trained network gains by moving its features is the subject of [[Limitations of the kernel regime]].
- **It is a wide limit, not a finite network.** At a finite number of features the estimator is the random features model, whose error has a different curve: the source of the wide-limit result notes, citing [[ghorbani2021linearized]], that random features methods can only learn linear functions for `N = O_d(d^{2-\delta})` features ([[mei2022generalization]], Section 5.2.2), where `N` is the number of features. What happens between the two ends, at a finite width and a finite sample, is the conjecture recorded in [[Limitations of the kernel regime]].
- **The theorems above are about the sphere and a large dimension.** Inputs uniform on the sphere, rotationally invariant kernels, and a limit in which the dimension grows; the penalty threshold and the sample-size window are stated there, and neither is claimed for a general input distribution or a finite dimension.
- **The kernel is fixed before training.** The model has no learning rate, no initialization and no epochs: it is an estimator, not a training procedure. The optimization that reaches a kernel fit is convex and uneventful, which is why the model answers questions about what can be learned and not about how training behaves.

## See also

- [[Random features model]] converges to this model as the number of its features grows ([[ghorbani2021linearized]], Section 3); [[Linear regression]] is ridge regression on the raw inputs, the finite-dimensional case that the kernel generalizes.
- [[Kernel methods]] for the language of reproducing kernel Hilbert spaces and the lazy regime.
- [[Limitations of the kernel regime]] for what a trained network gains beyond this model.
- [[Spectral bias]] for the order in which the degrees of a target are learned.
