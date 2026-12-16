---
type: result
summary: "In finite-width networks trained with squared loss, the interpolation peak sits where the rank of the Hessian at the optimum starts being set by the sample count and its smallest nonzero eigenvalue vanishes."
rigor: empirical
provenance: published
source: "[[singh2022phenomenology]]"
locator: "Section 4.1, Section 4.2, Section 4.3, Figure 1 and Appendix C"
assumes: ["[[A sample has a nonzero output-gradient norm at the optimum]]", "[[The external regularization goes to zero]]", "[[The network has a single output]]", "[[Proportional asymptotics]]", "[[The functional Hessian vanishes at the optimum]]", "[[The smallest nonzero Jacobian-covariance eigenvalue stays comparable to initialization]]", "[[The Jacobian columns at initialization are sub-Gaussian]]", "[[Downscaled MNIST inputs]]", "[[CIFAR-10]]", "[[MNIST]]", "[[Squared loss]]", "[[Stochastic gradient descent (definition)]]", "[[Trained to convergence on the training set]]"]
shows: ["[[Double descent]]"]
about: ["[[Double descent]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

For a finite-width neural network with $C$ outputs and $p$ parameters trained with the squared loss to a parameter vector $\theta^\star$ at a local optimum ([[Trained to convergence on the training set]]), the source reads the interpolation threshold from the rank of the Hessian $H$ of the training loss at $\theta^\star$: the peak sits where the rank starts being determined by the number of samples, $C n$, rather than by the number of parameters $p$, so that for the squared loss it is at $p \approx C n$ (for $C=1$, $p \approx n$). For a single output, the source's lower bound on the population risk contains the inverse of the smallest nonzero eigenvalue $\mu_{\mathrm{nz}}(H)$ of that Hessian, which tends to zero at the same transition. In experiments on [[Downscaled MNIST inputs|downscaled MNIST]] with two- and three-layer [[Multilayer perceptron|multilayer perceptrons]] with ReLU activations trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the squared loss, the test loss peaks near the threshold $p \approx C n$ and the minimum nonzero eigenvalue of the Hessian at the optimum falls toward zero in the precise neighborhood of the maximum; the source reports the same trend on downsampled [[CIFAR-10]] and [[MNIST]]. It also shows in a linear regression example that adding redundant features moves the interpolation threshold away from the raw parameter count and that the Hessian rank still locates it.

```quote
More intuitively,
double descent occurs at the transition when the Hessian rank starts being dictated by the # of samples (i.e., when over-parameterized) rather than being governed by the # of parameters (i.e., when under-parameterized), e.g., for MSE when $p\approx Kn$ and note $Kn$ is precisely the rank of the Hessian in the over-parameterized regime ($Kn>p$). As a matter of fact, in practice, there might be redundancies due to either duplicates or linearly dependent features/samples, as well as parameters. For instance, in Figure 15 we show a simple example of linear regression
where the interpolation threshold can be changed arbitrarily by changing the extent of redundancy in the design matrix. [...]
Alongside the population loss (empirically measured on a test set) — which peaks at the interpolation threshold of $p\approx KN$ — we plot the trend of the minimum non-zero eigenvalue. As predicted by our theory, this eigenvalue indeed tends to zero (note the log scale), in both the settings, around the precise neighborhood where the population loss takes its maximum value.
```

> [!notation]
> - $C$ — the number of outputs or classes.
> - $\theta^\star$ — the parameter vector at the local optimum reached by training.
> - $\mu_{\mathrm{nz}}(H)$ — the smallest nonzero eigenvalue of that Hessian, where $r$ is its rank.
> - $r$ — the rank of the Hessian $H$.
> - $\sigma_{\min}^2$ — the minimum squared gradient of the loss with respect to the model output over the samples where it is positive.
> - $\widetilde{\mathcal{L}}_S(\theta^\star)$ — the expected one-sample training loss of the source's Theorem 3, evaluated at $\theta^\star$.
> - $c$ — a constant depending on the sub-Gaussian norm of the Jacobian columns.

## Method

The source derives the population risk through an add-one-in influence-function expansion (Theorem 3) and, under Assumption A1, with a single output and in the limit $\lambda \to 0$ of external regularization ([[The external regularization goes to zero]]), bounds it below by the expected one-sample training loss $\widetilde{\mathcal{L}}_S(\theta^\star)$ plus a term proportional to $\sigma_{\min}^2/\mu_{\mathrm{nz}}(H)$ (Theorem 4), with $r = \operatorname{rank}(H)$ and $\sigma_{\min}^2$ the minimum of the squared output-gradient norm over the samples where it is positive; under assumptions A2–A4 (vanishing functional Hessian at the optimum, the smallest nonzero Jacobian-covariance eigenvalue comparable to its initialization value, and sub-Gaussian columns of the Jacobian at initialization) Theorem 5 specializes this to the squared loss and gives a denominator $(\sqrt{n}-c\sqrt{p})^2$ in the proportional regime $p,n\to\infty$ with $p/n$ fixed ([[Proportional asymptotics]]). The empirical curves are from two- and three-layer fully connected ReLU networks on MNIST1D and two-layer fully connected ReLU networks on downsampled CIFAR-10 and MNIST, trained by SGD with learning rate $0.5$ decaying by a factor $0.75$ every quarter of training, for 5,000 epochs on MNIST1D (and 20,000 epochs on downsampled CIFAR-10 and MNIST), with the full Hessian computed exactly in double precision at the optimum; the source averages over five seeds. The linear-regression example varies the number of redundant columns in the design matrix.

## Remarks

- The lower-bound assumptions A2–A4 are not proved for arbitrary networks; the source motivates them empirically and calls their practical applicability an open area (Sections 4 and 5).
- For cross-entropy loss the source reports in Section 5 a peak near $p \approx n$ together with the entire Hessian vanishing there (Fact 6), and leaves the "vanishing Hessian hypothesis" — that SGD finds critical points with zero Hessian near that threshold — for further work. This note states only the squared-loss result.
- The Hessian is evaluated at the converged optimum, so the result locates the peak from a quantity available after training has finished; the source does not measure early-epoch correlates.
