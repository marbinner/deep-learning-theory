---
type: concept
aliases: [Ridgeless interpolation, Minimum norm interpolation]
summary: Gradient descent on least squares from zero initialization converges to the interpolant of smallest norm, and in the overparameterized regime the risk of that interpolant has a closed form.
home: "[[Generalization]]"
prerequisites: ["[[Implicit bias of gradient descent]]", "[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]"]
status: established
review: draft
---

> [!claim]
> With more parameters than training examples, least squares has many exact solutions. Gradient descent started at zero ends at the one of smallest norm, and in the proportional limit the risk of that interpolant is an explicit function of the ratio of parameters to samples.

**Minimum-norm interpolation** is the name for two facts that together make least squares the standard testbed of [[overparameterization]]: the algorithm, and the estimator it reaches. When the design matrix $X$ of [[Linear regression (definition)|linear regression]] has rank $n$ and more columns than rows, an affine set of dimension $p - n$ of parameter vectors fits the labels exactly, noise included; the one of smallest norm is the [[minimum-norm least squares estimator]]. [[hastie2022surprises]] show that gradient descent on the least squares loss from $\theta_0 = 0$ converges to it, and compute its limiting risk as $n, p \to \infty$ with $p/n \to \gamma$. That risk curve is the [[double descent]] of the interpolating estimator, and it is what the figure below shows.

```widget
id: double-descent-least-squares
caption: The [[out-of-sample prediction risk]] of the [[minimum-norm least squares estimator]] against the ratio $p/n$ of parameters to samples, for noise of variance one. The curve is the limit of [[Asymptotic risk of minimum-norm least squares with isotropic features]], split into its variance and its squared bias; the dots are a simulation at finite $n$: inputs with independent standard normal entries, the risk computed in closed form given the inputs, averaged over draws. Raise the signal-to-noise ratio and the peak at $p/n = 1$ stays, while the second descent reaches further down.
```

## Intuition

![[Minimum-norm least squares estimator]]

The estimator is the solution of a constrained problem: among all parameter vectors that fit the training data, take the one closest to the origin. Hastie et al. define it as the minimum $\ell_2$ norm least squares solution and give it the pseudoinverse form $\hat\beta = (X^\top X)^{+} X^\top y$ [[hastie2022surprises]]. It is also the limit of [[Ridge estimator|ridge regression]] as the penalty $\lambda$ goes to zero, which is why they call it *ridgeless* [[hastie2022surprises]]. When $X$ has rank $n$ it interpolates: every training label is reproduced exactly, whatever noise the labels carry.

The reason gradient descent from zero lands on it is that the update stays inside the row space of $X$. Every step adds a multiple of $X^\top(y - X\theta_t)$, a vector of the row space, and $\theta_0 = 0$ lies in it too. So every iterate is a linear combination of the training inputs. The exact fits form an affine set, and exactly one point of that set lies in the row space: the minimum-norm one. The limit of the iterates is that point, because it is the only exact fit the row space contains — the argument of [[hastie2022surprises]] in the proof of their Proposition 1. The zero initialization matters: a component of $\theta_0$ in the null space of $X$ is never changed by any update, and would remain in the limit.

The selection is an instance of [[Implicit bias]]: the objective does not prefer one exact fit to another, and the algorithm chooses anyway. This is the simplest instance of that bias. In classification the norm diverges and the direction converges instead, to the [[maximum-margin classifier]]; the comparison is on [[Implicit bias of gradient descent]].

## The smallest model that shows it

The smallest setting is linear regression with $p > n$ samples-worth of features and zero initialization. The data matrix $X \in \mathbb{R}^{n \times p}$ has rank $n$, the labels are $y = X\beta + \varepsilon$, and the algorithm is

$$\theta_t = \theta_{t-1} + \eta \, X^\top (y - X \theta_{t-1}), \qquad t = 1, 2, 3, \dots,$$

with a step size $0 < \eta \le 1 / \lambda_{\max}(X^\top X)$. The step-size bound guarantees convergence to some exact fit; the row-space argument of the previous section then identifies the limit. The proof is the one-line observation about the updates [[hastie2022surprises]].

A worked example makes the selection visible, and is my own, not the source's. With $n = 2$ and $p = 3$, take

$$X = \begin{pmatrix} 1 & 0 & 0 \\ 0 & 1 & 1 \end{pmatrix}, \qquad y = \begin{pmatrix} 1 \\ 1 \end{pmatrix}.$$

> [!notation]
> - $a$ — the free coordinate of the exact fits in this example.

The exact fits are the vectors $(1, a, 1 - a)$ with $a \in \mathbb{R}$: the label of the first row fixes the first coordinate, and the second row fixes only the sum of the last two. Their squared norms are $1 + a^2 + (1-a)^2 = 1 + 2\left(a - \tfrac{1}{2}\right)^2 + \tfrac{1}{2}$, smallest at $a = \tfrac{1}{2}$: the minimum-norm fit is $(1, \tfrac{1}{2}, \tfrac{1}{2})$. Gradient descent from $(0,0,0)$ adds, at every step, a multiple of $(1, 0, 0)^\top$ or $(0, 1, 1)^\top$ to $\theta_t$, so the iterates stay in the plane $x_2 = x_3$ of parameter space; the line of exact fits leaves that plane except at the single point $(1, \tfrac{1}{2}, \tfrac{1}{2})$, which is therefore the only candidate for the limit.

The risk of the selected fit is where the page's second half lives. Hastie et al. compute it exactly in the proportional limit, for isotropic features and a well-specified linear model, and the computation is the content of the next section.

## Formal statement

The selection is a proposition about the algorithm; the risk is a theorem about the estimator it selects. Both are from [[hastie2022surprises]], and both hold for the linear model with additive noise and proportional asymptotics $p/n \to \gamma$ that the second statement assumes.

![[Gradient descent from zero converges to the minimum-norm least squares solution]]

For the risk, the theorem splits the limit into the squared bias and the variance of the estimator. The variance decreases as $\gamma$ grows past one, because the fit to the noise is spread over more directions; the bias grows, because the row space of $X$ is an $n$-dimensional subspace of a $p$-dimensional feature space and accounts for less and less of it [[hastie2022surprises]].

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

The limit of the squared norm of the estimator itself follows from the same computation, and has the same shape as the risk: it rises on $(0,1)$, diverges at $\gamma = 1$, and falls on $(1, \infty)$ [[hastie2022surprises]].

The curve is the [[double descent]] of the interpolating estimator: below the threshold the risk is pure variance and climbs to the peak at $\gamma = 1$; beyond it the variance falls faster than the bias rises, at least for a strong enough signal, and the risk descends a second time. The phenomenon is named and documented empirically in [[benign overfitting]] and [[double descent]]; this page is the estimator whose curve they are about.

## Evidence and limits

**Where the theorems hold.** The selection needs the zero initialization, the step-size bound and the limit of infinite training time; nothing else about the data enters. The risk theorem needs the [[linear model with additive noise]], [[isotropic features with independent entries]] and [[proportional asymptotics]]: independent entries, not Gaussian ones. The source checks its own risk formula against finite-sample simulations in its figures 1 and 2 [[hastie2022surprises]].

**What the estimator does not do.** It is not optimal among interpolators. Hastie et al. compute the limiting risk of [[Ridge estimator|ridge regression]] with the penalty chosen optimally, and it is strictly better than the minimum-norm risk at every $\gamma$ and every signal-to-noise ratio, in the well-specified and the misspecified setting alike; the minimum-norm estimator is its special case $\lambda \to 0^+$ [[hastie2022surprises]]. Whether the minimum-norm interpolator attains the best achievable risk among all interpolating estimators is a separate question with a separate answer: [[The fundamental price of interpolation is of order n over m]] bounds the risk of any interpolating estimator from below and gives the ideal interpolator, which is not the minimum-norm one, an upper bound of the same order [[muthukumar2020harmless]].

**The signal-to-noise ratio decides whether interpolation helps.** With $\mathrm{SNR} = r^2/\sigma^2$ the ratio of the squared signal strength to the noise variance, the risk beyond the threshold is always worse than the risk of the null estimator $\tilde\beta = 0$ when $\mathrm{SNR} \le 1$; when $\mathrm{SNR} > 1$ it beats the null risk past $\gamma = \mathrm{SNR}/(\mathrm{SNR} - 1)$ and has a local minimum at $\gamma = \sqrt{\mathrm{SNR}} / (\sqrt{\mathrm{SNR}} - 1)$ [[hastie2022surprises]]. Fitting the noise exactly is not automatically cheap; it is cheap when the signal is strong relative to the noise.

**What the model leaves out.** The features are observed, not learned. The connection to networks runs through the lazy regime: in a wide network trained with a small enough change of parameters, the network is approximated by its linearization at the initialization, and the regression is linear regression on the frozen features $\nabla_\theta f(x; \theta_0)$ of the inputs $x$; under the universality hypothesis the risk of the linear model carries over [[hastie2022surprises]]. The source tests universality on one nonlinear model, a one-layer random feature map with a purely nonlinear activation, and proves (its Theorem 8, for the ridge-regularized estimator with the penalty sent to zero, and under standardization conditions on the activation) that its limiting variance and Bayes bias are the same as in the isotropic linear model [[hastie2022surprises]]. Learning the features can change the behaviour of an interpolator, and the source says so; what it changes is the subject of [[feature learning]]. The step-size bound of the selection proposition is a sufficient condition, not a necessary one; training at the [[edge of stability]] is outside it.

## Relation to other ideas

- [[Implicit bias of gradient descent]] — this page is the least-squares case of that overview: the same selection question, answered by a one-line row-space argument of [[hastie2022surprises]].
- [[Interpolation]] — the regime this page is about; the minimum-norm estimator is the interpolant the theory analyses, and the question of whether interpolation is benign is treated there.
- [[Double descent]] and [[Benign overfitting]] — the risk curve of the embedded theorem is the double descent of the interpolating estimator; the conditions under which its risk is close to the best possible are the subject of benign overfitting.
- [[Ridge estimator]] — the minimum-norm estimator is its $\lambda \to 0^+$ limit; with the penalty tuned optimally ridge is strictly better in risk, as the source computes.
- [[Overparameterization]] — the regime $p > n$ in which the choice among interpolants exists at all.
- [[Lazy and rich regimes]] — the regime in which the linearization, and with it this page, is the right description of a network.

What remains open is the extension beyond fixed features: the source proves its nonlinear case for a frozen random feature map and says that learning the features could change the behaviour of an interpolator [[hastie2022surprises]]. The bias of gradient descent beyond homogeneous networks is the open problem [[Implicit bias beyond homogeneous models]].