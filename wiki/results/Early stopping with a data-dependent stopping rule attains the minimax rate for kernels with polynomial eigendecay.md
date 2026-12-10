---
type: result
summary: With a random design, sub-Gaussian noise and a kernel whose eigenvalues decay polynomially, the gradient descent stopped by a rule computed from the data attains the minimax rate for the squared L2 error.
rigor: proved
kind: corollary
provenance: published
source: "[[raskutti2014earlystop]]"
locator: "Theorem 2 and Corollary 1"
assumes: ["[[Random design with sub-Gaussian label noise]]", "[[Target in the unit ball of a reproducing kernel Hilbert space]]", "[[Polynomial eigendecay of the kernel]]", "[[Gradient descent (definition)]]", "[[Squared loss]]", "[[Zero initialization]]", "[[Early stopping of an iterative algorithm]]"]
independent-of: [regime]
about: ["[[Early stopping]]"]
review: draft
---

Let the training examples satisfy [[Random design with sub-Gaussian label noise]], let the target lie in the unit ball of the reproducing kernel Hilbert space $\mathcal{H}$ of a kernel $K$ ([[Target in the unit ball of a reproducing kernel Hilbert space]]), with $\sup_x \lvert f(x) \rvert \le M$ for every $f$ in the unit ball, and let the kernel have [[Polynomial eigendecay of the kernel|polynomial eigendecay]] of exponent $\nu > 1/2$. Run [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]] from [[zero initialization]], on the coefficients of the estimate in the span of the kernel at the training inputs, as in the source's Eq. (9), with step sizes $\eta_0, \eta_1, \dots$ that satisfy $0 \le \eta_k \le \min\{1, 1/\lambda_{\max}(K(X,X)/n)\}$, are non-increasing, and whose running sum $E_t = \sum_{k=0}^{t-1} \eta_k$ diverges as $t \to \infty$. Stop at the time

$$\hat\tau = \min\left\{ t \in \mathbb{N} : \widehat{\mathcal{R}}_K\left(1/\sqrt{E_t}\right) > \left(2\mathrm{e}\sigma E_t\right)^{-1} \right\} - 1 ,$$

the first time at which the local empirical Rademacher complexity of the kernel at scale $1/\sqrt{E_t}$ exceeds $(2\mathrm{e}\sigma E_t)^{-1}$, minus one. Then there is a universal constant $c_5$ such that

$$\mathbb{E}\left[ \lVert \hat f_{\hat\tau} - f^\star \rVert_{L_2}^2 \right] \le c_5 \left( \frac{\sigma^2}{n} \right)^{\frac{2\nu}{2\nu+1}} ,$$

where $\hat f_t$ is the function estimate after $t$ steps and the expectation is over the training sample. This is the minimax rate for the class, so the data-dependent rule loses nothing in order from the best possible estimator.

```quote
Suppose that in addition to the assumptions of
Theorem 2, the kernel class $\mathcal{H}$ satisfies the
polynomial eigenvalue decay (23) for some parameter
$\nu>1/2$. Then there is a universal constant $c_{5}$ such
that
[...]
The proof, provided in
Section 4.3, involves showing that the
population critical rate (20) is of the order
$\mathcal{O}(n^{-\frac{2\nu}{2\nu+1}})$. By known results
on non-parametric regression [34, 41], the error
bound (25) is minimax-optimal.
```

> [!notation]
> - $\hat\tau$ — the stopping time that the rule computed from the data selects; it is the stopping time $\tau$ of early stopping, marked as computed from the sample.
> - $\hat f_t$ — the function estimate after $t$ steps of the gradient descent.
> - $E_t$ — the running sum of the learning rates up to step $t$; the source writes it `\eta_t`.
> - $\widehat{\mathcal{R}}_K(\varepsilon)$ — the local empirical Rademacher complexity of the kernel at scale $\varepsilon$, $\left( \frac{1}{n} \sum_{j=1}^{n} \min\{\hat\mu_j, \varepsilon^2\} \right)^{1/2}$.
> - $\hat\mu_j$ — the $j$-th eigenvalue of the empirical kernel matrix $K(X,X)/n$, in decreasing order.
> - $M$ — a bound on the sup norm of every function in the unit ball of $\mathcal{H}$; the source writes it `B`.
> - $c_5$ — a universal constant in the rate bound.

## Proof

The source proves Theorem 2 in Section 4.2 and the corollary in Section 4.3. The proof shows that the estimate at the stopping time is close in the empirical norm to the target with an error of order the critical empirical radius, transfers the empirical bound to the $L^2(\mathbb{P})$ norm over a bounded Hilbert ball, and then bounds the critical population rate by $(\sigma^2/n)^{2\nu/(2\nu+1)}$ under the eigendecay. Known minimax lower bounds for non-parametric regression match the exponent.

## Remarks

- The source writes the stopping time as `\widehat{T}`, the running sum of the step sizes as `\eta_{t}`, the empirical eigenvalues as `\widehat{\lambda}_{i}` and the rate constant as `c_{5}`; this note writes $\hat\tau$, $E_t$, $\hat\mu_j$ and keeps $c_5$. The source's eigenvalues `\lambda_{k}` of the kernel are written $\mu_k$ in the wiki's notation.
- The rule is computed from the training sample alone: it uses the empirical eigenvalues of the kernel matrix and an estimate of the noise variance, and no hold-out or cross-validation data (Section 3.1). The source estimates the noise variance by the method of Hall and Marron in its simulations (Section 3.2).
- The rate is the same as the one that kernel ridge regression attains with an optimally chosen penalty under the same eigendecay, and the paper proves the analogous bound for kernel ridge regression with the inverse penalty chosen by the same criterion (its Proposition 1). The comparison is of rates, not of constants: both carry a universal constant that the source does not compute.
- The source's loss is half the average squared loss of the training sample; halving a loss is the same as halving the step sizes, which changes no rate. The statement is for the squared $L^2(\mathbb{P})$ error. The source's Theorem 1 also gives a high-probability bound on the empirical squared error at the stopping time and a lower bound for later iterations; its Corollary 1 gives a lower bound for every iterate when the eigenvalues also decay no faster than $k^{-2\nu}$.
- The result is at every sample size, so the `regime` part of the setup is listed under `independent-of`; the constant is universal and the rate is in $n$.
