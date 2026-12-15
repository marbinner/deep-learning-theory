---
type: assumption
summary: The dimension, the sample size, the width, the step size and the initialization variance of the two-layer convolutional network each lie in an explicit range, jointly large enough for the signal-noise analysis of its training.
assumes: ["[[Two-patch data with a Gaussian noise patch]]", "[[Small constant learning rate]]"]
source: "[[cao2022benign]]"
locator: "Condition 4.2"
models: ["[[Two-layer network]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

The dimension $d$, the sample size $n$, the width $m$, the learning rate $\eta$ and the initialization variance $\sigma_0^2$ of the two-layer convolutional network satisfy, jointly:

1. the dimension is large: $d = \tilde\Omega(m^{2 \vee [4/(q-2)]} n^{4 \vee [(2q-2)/(q-2)]})$, and the symbol between the two exponents of each power is the maximum of the two.
2. the sample size and the width are at least polylogarithmic in the dimension: $n, m = \Omega(\mathrm{polylog}(d))$;
3. the learning rate is [[Small constant learning rate|small]]: $\eta \le \tilde O(\min\{\lVert\mu\rVert_2^{-2}, \sigma_{\mathrm{p}}^{-2}d^{-1}\})$;
4. the initialization variance is chosen so that
$$\tilde O(nd^{-1/2})\cdot\min\{(\sigma_{\mathrm{p}}\sqrt d)^{-1}, \lVert\mu\rVert_2^{-1}\} \le \sigma_0 \le \tilde O(m^{-2/(q-2)}n^{-[1/(q-2)] \vee 1})\cdot\min\{(\sigma_{\mathrm{p}}\sqrt d)^{-1}, \lVert\mu\rVert_2^{-1}\}.$$

```quote
Our results are based on the following conditions on the dimension $d$, sample size $n$, neural network width $m$, learning rate $\eta$, initialization scale $\sigma_{0}$.

#### Condition 4.2 .

Suppose that

- 1.

Dimension $d$ is sufficiently large: $d=\widetilde{\Omega}(m^{2\vee[4/(q-2)]}n^{4\vee[(2q-2)/(q-2)]})$.

- 2.

Training sample size $n$ and neural network width $m$ satisfy $n,m=\Omega(\polylog(d))$.

- 3.

The learning rate $\eta$ satisfies $\eta\leq\widetilde{O}(\min\{\|\bm{\mu}\|_{2}^{-2},\sigma_{p}^{-2}d^{-1}\})$.

- 4.

The standard deviation of Gaussian initialization $\sigma_{0}$ is appropriately chosen such that $\widetilde{O}(nd^{-1/2})\cdot\min\{(\sigma_{p}\sqrt{d})^{-1},\|\bm{\mu}\|_{2}^{-1}\}\leq\sigma_{0}\leq\widetilde{O}(m^{-2/(q-2)}n^{-[1/(q-2)]\vee 1})\cdot\min\{(\sigma_{p}\sqrt{d})^{-1},\|\bm{\mu}\|_{2}^{-1}\}$.
```

> [!notation]
> - $z$ — the argument of the activation, the pre-activation of one filter on one patch; the source writes it in bold as `\mathbf{z}` where it is a vector.
> - $q$ — the exponent of the activation $\max(0, z)^q$, with $q > 2$; the source writes it `q`.
> - $\mu$ — the signal direction of the [[Two-patch data with a Gaussian noise patch|two-patch data model]]; the source writes it in bold as `\bm{\mu}`.
> - $\sigma_{\mathrm{p}}$ — the standard deviation of the noise patch; the source writes it `\sigma_{p}`, and the wiki writes the subscript upright because $p$ alone is the number of parameters.
> - $\sigma_0$ — the standard deviation of the Gaussian initialization of the filters; the source writes it `\sigma_{0}`.
> - $\mathrm{polylog}$ — a polylogarithmic function of its argument; the source writes it upright as `\polylog`.

## Remarks

- This is Condition 4.2 of [[cao2022benign]]; both Theorem 4.3 and Theorem 4.4 hold under it.
- The condition on $d$ ensures the over-parameterized setting; the condition on $n$ and $m$ ensures the statistical properties of the training data and of the initialization hold with probability at least $1 - d^{-1}$; the conditions on $\eta$ and $\sigma_0$ ensure that gradient descent minimizes the training loss effectively (Section 4 of the source).
- When $\sigma_{\mathrm{p}} = O(d^{-1/2})$ and $\lVert\mu\rVert_2 = O(1)$, the step size can be chosen as large as $\tilde O(1)$ and the initialization as large as $\tilde O(m^{-2/(q-2)}n^{-[1/(q-2)]\vee 1})$ (Section 4 of the source).
- The source writes the norm with `\|` and the noise standard deviation as `\sigma_{p}`; this wiki writes $\lVert \cdot \rVert$ and $\sigma_{\mathrm{p}}$.