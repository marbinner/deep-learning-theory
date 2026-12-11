---
type: definition
kind: quantity
summary: The exponent r of an abc-parametrization, built from the width powers of its weights, initializations and learning rate, such that the change of the last-layer embedding during training is of order m to the power minus r.
source: "[[yang2021feature]]"
locator: "Definition 3.2"
about: "[[Parametrizations and scaling limits]]"
review: draft
---

For a [[Multilayer perceptron]] of width $m$ in an abc-parametrization — weights $W^{(l)} = m^{-a^{(l)}} w^{(l)}$, entries of $w^{(l)}$ initialized with variance $m^{-2\beta^{(l)}}$, learning rate $\eta m^{-c}$ — the **stability exponent** is

$$r = \min\bigl(a^{(L+1)} + \beta^{(L+1)},\; 2a^{(L+1)} + c\bigr) + c - 1 + \min_{1 \le l \le L}\bigl[2a^{(l)} + \mathbf{1}(l = 1)\bigr],$$

the exponent such that the change of the last-layer embedding $\Delta x_t^{(L)}$ during training is of order $m^{-r}$ coordinatewise. For a stable abc-parametrization the exponent is non-negative, $r \ge 0$ (the source's Theorem 3.3); for a nontrivial stable abc-parametrization, the source's Theorems 3.6 and 3.8 say it admits feature learning exactly when $r = 0$ and is in the kernel regime exactly when $r > 0$.

> [!notation]
> - $a^{(l)}$ — the power of $m$ by which the weight matrix of layer $l$ is divided in the parametrization.
> - $\beta^{(l)}$ — half the exponent of $m$ in the initialization variance of the trainable parameter of layer $l$: the source's $b_l$.
> - $c$ — the power of $m$ by which the learning rate is multiplied: the learning rate is $\eta m^{-c}$.
> - $r$ — the stability exponent of [[Stability exponent]].
> - $\mu$ — the symbol the sources use for the Maximal Update Parametrization, written $\mu$P.
> - $\Delta$ — the change of a quantity from its value at initialization.
> - $\xi$ — the input: the source writes it `\xi`, this wiki writes it $x$.

```quote
For any abc-parametrization, we write $r$ for the quantity [...] For example, in NTP, $r=1/2$, while in MFP (when $L=1$), $r=0$. Intuitively, $r$ is the exponent such that $\Delta x_{t}^{L}(\xi)=\Theta(n^{-r})$. Thus, to avoid activation blowup, we want $r\geq 0$; to perform feature learning, we want $r=0$.
```

## Remarks

- The source writes the width as `n` and the layers as `l = 1, \dots, L+1` with `L+1` the output layer; this wiki writes the width $m$, so the statement above uses $m$ where the quote uses `n`.
- The neural tangent parametrization has $r = 1/2$ and the mean-field parametrization of one hidden layer has $r = 0$; in $\mu$P every per-layer exponent $r_l = 0$, so every layer is updated maximally (the source's Proposition 5.3).
- $r$ is a function of the exponents $a^{(l)}, \beta^{(l)}, c$; changing $a^{(l)}$ and $\beta^{(l)}$ while holding $a^{(l)} + \beta^{(l)}$ fixed changes the effective learning rate of layer $l$ without changing the function at initialization.
- The equivalences hold only for a nontrivial stable abc-parametrization under the source's Assumption 3.1 on the nonlinearity; the source notes that feature learning can also occur in a trivial parametrization.
- This wiki writes $\beta^{(l)}$ for the initialization exponent where the source writes $b_l$, because $b^{(l)}$ is the bias vector of layer $l$ throughout the wiki.