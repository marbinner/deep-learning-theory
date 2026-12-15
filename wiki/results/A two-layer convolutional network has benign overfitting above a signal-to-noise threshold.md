---
type: result
summary: "A two-layer convolutional network on two-patch data learns the signal, not the noise: test loss at most six times an accuracy plus an exponentially small term when the sample size times the signal-to-noise ratio to the power q is constant."
rigor: proved
kind: theorem
provenance: published
source: "[[cao2022benign]]"
locator: "Theorem 4.3"
assumes: ["[[Two-patch data with a Gaussian noise patch]]", "[[Condition on the dimension, sample size, width, step size and initialization scale of a two-patch convolutional model]]", "[[Gaussian initialization of the filters of a two-layer convolutional network]]", "[[Full-batch training]]", "[[Logistic loss]]"]
independent-of: []
shows: ["[[Benign overfitting]]"]
quantity: ["[[Out-of-sample prediction risk]]"]
uses: ["[[Memorization of the training set]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let the data be the [[Two-patch data with a Gaussian noise patch|two-patch data model]] of [[cao2022benign]]: each of the $n$ training points carries one patch equal to a signed signal $y_i \mu$ and one patch a Gaussian noise vector orthogonal to $\mu$, with the signal-to-noise ratio $\mathrm{SNR} = \lVert\mu\rVert_2/(\sigma_{\mathrm{p}}\sqrt d)$, where $\sigma_{\mathrm{p}}$ is the standard deviation of the noise patch. Train a two-layer [[Convolutional networks|convolutional network]] with activation $\max(0, z)^q$, $q > 2$, its second layer fixed, by [[Full-batch training|full-batch gradient descent]] on the [[Logistic loss|logistic loss]] of its margin from a [[Gaussian initialization of the filters of a two-layer convolutional network|Gaussian initialization]] of the filters, under [[Condition on the dimension, sample size, width, step size and initialization scale of a two-patch convolutional model|the joint condition on the dimension, the sample size, the width, the step size and the initialization scale]] of the source. If

$$n\,\mathrm{SNR}^q = \tilde\Omega(1),$$

then with probability at least $1 - d^{-1}$ there is a time $t$ within $\tilde O(\eta^{-1}m\sigma_0^{-(q-2)}\lVert\mu\rVert_2^{-q} + \eta^{-1}\varepsilon^{-1}m^3\lVert\mu\rVert_2^{-2})$ steps at which at least one filter learns the signal, the training loss is at most $\varepsilon$, and

$$L_{\mathrm{test}}(W^{(t)}) \le 6\varepsilon + \exp(-n^2),$$

while at the end $T$ of the interval the noise coefficients stay small, $\max_{j,r,i}|\rho_{j,r,i}^{(T)}| = \tilde O(\sigma_0\sigma_{\mathrm{p}}\sqrt d)$.

The trained network therefore interpolates the noisy labels while its test loss is at most $6\varepsilon + \exp(-n^2)$, which is at most six times the accuracy $\varepsilon$ that the training loss is driven below up to the additive term: the overfitting is [[Benign overfitting|benign]].

```quote
#### Theorem 4.3 .

For any $\epsilon>0$, let $T=\widetilde{\Theta}(\eta^{-1}m\sigma_{0}^{-(q-2)}\|\bm{\mu}\|_{2}^{-q}+\eta^{-1}\epsilon^{-1}m^{3}\|\bm{\mu}\|_{2}^{-2})$. Under Condition 4.2, if $n\cdot\mathrm{SNR}^{q}=\widetilde{\Omega}(1)$11
1

Here the $\widetilde{\Omega}(\cdot)$ hides an $\polylog(\epsilon^{-1})$ factor. This applies to Theorem 4.4 as well., then with probability at least $1-d^{-1}$, there exists $0\leq t\leq T$ such that:

- 1.

The CNN learns the signal: $\max_{r}\gamma_{j,r}^{(t)}=\Omega(1)$ for $j\in\{\pm 1\}$.

- 2.

The CNN does not memorize the noises in the training data: $\max_{j,r,i}|\rho_{j,r,i}^{(T)}|=\widetilde{O}(\sigma_{0}\sigma_{p}\sqrt{d})$.

- 3.

The training loss converges to $\epsilon$, i.e., $L_{S}(\mathbf{W}^{(t)})\leq\epsilon$.

- 4.

The trained CNN achieves a small test loss: $L_{\mathcal{D}}(\mathbf{W}^{(t)})\leq 6\epsilon+\exp(-n^{2})$
```

> [!notation]
> - $z$ — the argument of the activation, the pre-activation of one filter on one patch; the source writes it in bold as `\mathbf{z}` where it is a vector.
> - $q$ — the exponent of the activation $\max(0, z)^q$, with $q > 2$; the source writes it `q`.
> - $\mu$ — the signal direction, the vector that the signal patch of every point is a signed multiple of; the source writes it in bold as `\bm{\mu}`.
> - $\mathrm{SNR}$ — the signal-to-noise ratio $\lVert\mu\rVert_2/(\sigma_{\mathrm{p}}\sqrt d)$; the source writes it upright as `\mathrm{SNR}`.
> - $\varepsilon$ — the accuracy that the training loss is driven below; the source writes it `\epsilon`.
> - $\sigma_0$ — the standard deviation of the Gaussian initialization of the filters; the source writes it `\sigma_{0}`.
> - $\sigma_{\mathrm{p}}$ — the standard deviation of the noise patch; the source writes it `\sigma_{p}`, and the wiki writes the subscript upright because $p$ alone is the number of parameters.
> - $L_{\mathrm{train}}$, $L_{\mathrm{test}}$ — the training loss and the test loss of the source, the empirical and the population loss of the logistic loss of its margin; the source writes them `L_{S}` and `L_{\mathcal{D}}`, and the wiki writes them with upright subscripts because $L$ alone is the depth and $S$ alone the sample.
> - $T$ — the bound on the number of steps within which the theorem places the good time.
> - $\rho_{j,r,i}^{(t)}$ — the coefficient of the noise patch $\xi_i$ in the decomposition of the filter $w_{j,r}$ of Definition 4.1 of the source; the source writes it in bold-free text as `\rho` with the subscript `j,r,i`.
> - $r$ — the index of a filter; the source writes it as a subscript `r` on the filter weights.

## Proof

Theorem 4.3 of [[cao2022benign]], proved by tracking the coefficients of the decomposition of the filters into the initialization, the signal direction and the noise directions of its Definition 4.1 through gradient descent, and showing that the signal coefficients grow to a constant while the noise coefficients stay of order $\sigma_0\sigma_{\mathrm{p}}\sqrt d$.

## Remarks

- The theorem places a good time inside an interval, not a statement about the limit of training, and its test-loss bound is at that time; the paper states no guarantee at every $t$ in the interval.
- The condition is a threshold in the signal-to-noise ratio: [[A two-layer convolutional network memorizes noise below a signal-to-noise threshold]] proves the opposite regime, in which the network memorizes the noise and its test loss is of constant order, so the two together are a phase transition between benign and harmful overfitting.
- The source states that the analysis is not in the [[Neural tangent kernel|neural tangent kernel]] regime: the distance of the weights from their initialization can be as large as a polynomial in the width.
- The source writes the noise-patch standard deviation as `\sigma_{p}`; this note writes it with an upright subscript, because $p$ alone is the number of parameters in this wiki.