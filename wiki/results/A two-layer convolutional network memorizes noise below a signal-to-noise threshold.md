---
type: result
summary: "A two-layer convolutional network on two-patch data memorizes the noise, not the signal, with test loss of constant order, when the inverse sample size times the signal-to-noise ratio to the minus activation exponent is constant order."
rigor: proved
kind: theorem
provenance: published
source: "[[cao2022benign]]"
locator: "Theorem 4.4"
assumes: ["[[Two-patch data with a Gaussian noise patch]]", "[[Condition on the dimension, sample size, width, step size and initialization scale of a two-patch convolutional model]]", "[[Gaussian initialization of the filters of a two-layer convolutional network]]", "[[Full-batch training]]", "[[Logistic loss]]"]
independent-of: []
excludes: ["[[Benign overfitting]]"]
quantity: ["[[Out-of-sample prediction risk]]"]
uses: ["[[Memorization of the training set]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let the data be the [[Two-patch data with a Gaussian noise patch|two-patch data model]] of [[cao2022benign]] and let the network, the training and the [[Condition on the dimension, sample size, width, step size and initialization scale of a two-patch convolutional model|conditions]] be as in [[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]]. If

$$n^{-1}\,\mathrm{SNR}^{-q} = \tilde\Omega(1),$$

then with probability at least $1 - d^{-1}$ there is a time $t$ within $\tilde O(\eta^{-1}m n(\sigma_{\mathrm{p}}\sqrt d)^{-q}\sigma_0^{-(q-2)} + \eta^{-1}\varepsilon^{-1}nm^3d^{-1}\sigma_{\mathrm{p}}^{-2})$ steps at which the network memorizes the noise of the training data, does not learn the signal sufficiently, drives the training loss below $\varepsilon$, and

$$L_{\mathrm{test}}(W^{(t)}) = \Theta(1).$$

The network interpolates the noisy labels at a constant test loss: the overfitting is not [[Benign overfitting|benign]]. Together with [[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]], this is a phase transition in the signal-to-noise ratio between the two regimes.

```quote
#### Theorem 4.4 .

For any $\epsilon>0$, let $T=\widetilde{\Theta}(\eta^{-1}m\cdot n(\sigma_{p}\sqrt{d})^{-q}\cdot\sigma_{0}^{-(q-2)}+\eta^{-1}\epsilon^{-1}nm^{3}d^{-1}\sigma_{p}^{-2})$. Under Condition 4.2,
if $n^{-1}\cdot\mathrm{SNR}^{-q}=\widetilde{\Omega}(1)$, then with probability at least $1-d^{-1}$, there exists $0\leq t\leq T$ such that:

- 1.

The CNN memorizes noises in the training data: $\max_{r}\overline{\rho}_{y_{i},r,i}^{(t)}=\Omega(1)$.

- 2.

The CNN does not sufficiently learn the signal: $\max_{j,r}\gamma_{j,r}^{(t)}\leq\widetilde{O}(\sigma_{0}\|\bm{\mu}\|_{2})$.

- 3.

The training loss converges to $\epsilon$, i.e., $L_{S}(\mathbf{W}^{(t)})\leq\epsilon$.

- 4.

The trained CNN has a constant order test loss: $L_{\mathcal{D}}({\mathbf{W}}^{(t)})=\Theta(1)$.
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
> - $T$ — the bound on the number of steps within which the theorem places the memorizing time.
> - $\gamma_{j,r}^{(t)}$, $\rho_{j,r,i}^{(t)}$ — the coefficients of the signal-noise decomposition of the filters of Definition 4.1 of the source: the first measures the progress on the signal, the second the degree of noise memorization.
> - $r$ — the index of a filter; the source writes it as a subscript `r` on the filter weights.

## Proof

Theorem 4.4 of [[cao2022benign]], proved with the same signal-noise decomposition of Definition 4.1 as [[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]]: under the condition the noise coefficients grow to a constant while the signal coefficients stay of order $\sigma_0\lVert\mu\rVert_2$.

## Remarks

- The condition is the opposite of that of [[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]] up to logarithmic factors, and the two theorems together are the phase transition the source illustrates in its Figure 1; the slim band between the two regimes is not characterized by the source.
- The theorem places a memorizing time inside an interval, not a statement about the limit of training.
- The memorization here is of the noise coefficients of the training points, in the sense of the signal-noise decomposition; it is not the [[Memorization of the training set|memorization]] of a generative model.