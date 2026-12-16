---
type: result
summary: "Truncating the neural tangent hierarchy at an even order approximates the finite-width output and kernel dynamics up to a time that grows with the width as a power of the width divided by logarithmic factors."
rigor: proved
kind: theorem
provenance: published
source: "[[huang2020dynamics]]"
locator: "Theorem 2.6"
assumes: ["[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Positive-definite tangent kernel at initialization]]", "[[Smooth activation with bounded derivatives up to a fixed order]]", "[[Normalized inputs in general position up to a fixed order]]", "[[Gaussian initialization of a deep network with equal hidden widths]]"]
uses: ["[[Neural tangent hierarchy]]", "[[Neural tangent kernel (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Finite-width corrections]]"]
review: draft
---

Consider the fully connected network of [[Gaussian initialization of a deep network with equal hidden widths]], with smooth activation satisfying [[Smooth activation with bounded derivatives up to a fixed order]], training inputs satisfying [[Normalized inputs in general position up to a fixed order]], and initial tangent kernel matrix satisfying [[Positive-definite tangent kernel at initialization]] with smallest eigenvalue at least $\mu > 0$. Train the parameters by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] from the random initialization. Let $f_t$ be the network output and $K_t^{(2)}$ its neural tangent kernel at time $t$; let $\tilde f_t$ and $\tilde K_t^{(2)}$ be the output and kernel of the order-$\chi$ truncated [[Neural tangent hierarchy]] for an even integer $\chi$, started from the same initial values with the order-$\chi$ kernel held fixed.

Then there are constants $c, C, C' > 0$ such that, for every time

$$t \le \min\left\{ \frac{c\sqrt{\mu m/n}}{(\log m)^C}, \; \frac{m^{\frac{\chi}{2(\chi+1)}}}{(\log m)^{C'}} \right\},$$

with high probability over the initialization,

$$\left(\sum_{i=1}^{n} \bigl(f_t(x_i)-\tilde f_t(x_i)\bigr)^2\right)^{1/2} \lesssim \frac{(1+t)t^{\chi-1}\sqrt{n}}{m^{\chi/2}} \min\left\{t,\frac{n}{\mu}\right\},$$

and for every pair of training inputs $x_i, x_j$,

$$\left|K_t^{(2)}(x_i,x_j) - \tilde K_t^{(2)}(x_i,x_j)\right| \lesssim \frac{(1+t)t^{\chi-1}}{m^{\chi/2}}\left(1+\frac{(1+t)t(\log m)^C}{m}\min\left\{t,\frac{n}{\mu}\right\}\right).$$

The right-hand sides can be made arbitrarily small by taking the truncation order $\chi$ large enough, provided the time stays within the constraint above. The width therefore sets both the size of the truncation error and how long the truncated hierarchy can track the finite-width dynamics.

```quote
Under Assumptions 2.1 and 2.2, we take an even $p$ and further assume that
$\displaystyle\lambda_{\min}\left[K_{0}^{(2)}(x_{\alpha},x_{\beta})\right]_{1\leqslant\alpha,\beta\leqslant n}\geqslant\lambda.$
Then there exist constants ${\mathtt{c}},{\mathtt{C}},{\mathtt{C}}^{\prime}>0$ such that for t
$\displaystyle t\leqslant\min\{{\mathtt{c}}\sqrt{\lambda m/n}/(\ln m)^{{\mathtt{C}}},m^{\frac{p}{2(p+1)}}/(\ln m)^{{\mathtt{C}}^{\prime}}\},$ (2.8)
the dynamic (2.1) can be approximated by the truncated dynamic (2.7),
$\displaystyle\left(\sum_{\beta=1}^{n}(f_{\beta}(t)-\tilde{f}_{\beta}(t))^{2}\right)^{1/2}\lesssim\frac{(1+t)t^{p-1}\sqrt{n}}{m^{p/2}}\min\left\{t,\frac{n}{\lambda}\right\},$ (2.9)
and
$\displaystyle|K_{t}^{(2)}(x_{\alpha},x_{\beta})-\tilde{K}_{t}^{(2)}(x_{\alpha},x_{\beta})|\lesssim\frac{(1+t)t^{p-1}}{m^{p/2}}\left(1+\frac{(1+t)t(\ln m)^{{\mathtt{C}}}}{m}\min\left\{t,\frac{n}{\lambda}\right\}\right).$ (2.10)
We remark that the error terms, i.e., the righthand sides of (2.9) and (2.10) can be arbitrarily small, provided that $p$ is large enough. [...] the truncated NTH (2.7) can approximate the original dynamic (2.1), (2.2) up to any precision provided that the time constraint (2.8) is satisfied.
```

> [!notation]
> - $\chi$ — the truncation order of the neural tangent hierarchy.
> - $\mu$ — a lower bound on the smallest eigenvalue of the initial tangent kernel matrix; the source writes `\lambda`.
> - $\tilde f_t$ — the output of the truncated neural tangent hierarchy at time $t$.
> - $C, C'$ — constants depending on the activation, the inputs, the depth and the truncation order $\chi$.
> - $c$ — a small positive constant depending on the same quantities.

## Proof

In the source, Appendix C proves Theorem 2.6 by integrating the difference between the full and truncated hierarchies using the a priori bounds of Theorem 2.3 and a Grönwall argument up to the time in (2.8).

## Remarks

- The source states the result for any width $m$ large enough for the high-probability event, not only for $m \gtrsim n^3$; the time horizon and the truncation error both improve as the width grows.
- This is an approximation of the finite-width kernel dynamics by a finite system of equations, not a direct comparison of the trained network with its first-order linearization at initialization.
- The source writes `p` for the truncation order and uses its own notation for the natural logarithm; this wiki reserves $p$ for the parameter count and writes $\log$.
