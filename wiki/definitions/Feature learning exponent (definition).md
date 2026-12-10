---
type: definition
kind: quantity
summary: The exponent that measures how the change of the last hidden layer's activation scales with the width in a parametrization, zero exactly when a nontrivial stable parametrization learns features.
source: "[[yang2021feature]]"
locator: "Definition 3.2"
review: draft
---

For an [[abc-parametrization (definition)|abc-parametrization]] of a network of $L$ layers with exponents $\alpha_l$, $\beta_l$ and $\gamma$, the **feature learning exponent** is

$$r = \min(\alpha_L + \beta_L,\, 2\alpha_L + \gamma) + \gamma - 1 + \min_{1 \le l \le L-1}\bigl[2\alpha_l + \mathbf{1}\{l = 1\}\bigr].$$

It is the exponent with which the change of the activation of the last hidden layer scales with the width: the coordinates of $z^{(L-1)}_t(x) - z^{(L-1)}_0(x)$ are of the same order as $m^{-r}$.

```quote
Definition 3.2 . For any abc-parametrization, we write $r$ for the quantity [...] For example, in NTP, $r=1/2$, while in MFP (when $L=1$), $r=0$. Intuitively, $r$ is the exponent such that $\Delta x_{t}^{L}(\xi)=\Theta(n^{-r})$. Thus, to avoid activation blowup, we want $r\geq 0$; to perform feature learning, we want $r=0$.
```

> [!notation]
> - $r$ — the feature learning exponent: the exponent with which the change of the last hidden layer's activation scales with the width.
> - $z^{(l)}_t$ — the activation of layer $l$ after $t$ steps of training; $z^{(l)}_0$ is its value at initialization.

## Remarks

- The source writes `a_l`, `b_l`, `c` and `n`; this note translates them to $\alpha_l$, $\beta_l$, $\gamma$ and $m$ as the [[abc-parametrization (definition)|definition of the family]] does, and counts $L$ layers including the output layer. Its sum over the hidden layers, from $l = 1$ to $L$, is the sum here from $l = 1$ to $L-1$.
- The exponent is the minimum over the layers of the exponents $r_l$ of Proposition 5.3, one for each hidden weight matrix, so $r = 0$ says that no layer's update blows up with the width and that at least one layer's update does not vanish; in the maximal update parametrization every $r_l$ is zero, but in general $r$ is only their minimum.
