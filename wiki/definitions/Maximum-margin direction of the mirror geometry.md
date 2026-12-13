---
type: definition
kind: object
summary: For linearly separable data and the norm a mirror potential induces, the direction in the unit ball of that norm that maximizes the smallest training margin, and the margin it attains.
source: "[[yang2026implicit]]"
locator: "Eq. (4)"
review: draft
---

For [[linearly separable data]] $(x_i, y_i)$ with $y_i \in \{-1, 1\}$ and the norm $\lVert \cdot \rVert_\psi$ that the smoothed mirror potential of [[Absolutely homogeneous smoothed mirror potential]] induces, the **maximum-margin direction of the mirror geometry** is

$$u = \arg\max_{v \,:\, \lVert v \rVert_\psi \le 1} \; \min_i \; y_i \, v^\top x_i ,$$

with **maximum margin**

$$\gamma_\psi = \max_{v \,:\, \lVert v \rVert_\psi \le 1} \; \min_i \; y_i \, v^\top x_i > 0 .$$

For the smoothed potential the maximizer is unique. The source writes the direction as `u` and the maximum margin as `\widehat{\gamma}`; this wiki writes the margin $\gamma_\psi$ to keep it apart from the $\hat\gamma$ of [[Gradient descent increases a smoothed normalized margin on a homogeneous network]].

```quote
Under Assumption 3, define the maximum margin of the dataset w.r.t. the norm $\left\lVert\cdot\right\rVert_{\psi}$ and the corresponding maximum-margin direction by

$\displaystyle\widehat{\gamma}$
$\displaystyle:=\max_{v:\left\lVert v\right\rVert_{\psi}\leq 1}\min_{i}\left\langle a_{i},v\right\rangle>0,$

(4)

$\displaystyle u$
$\displaystyle:=\argmax_{v:\left\lVert v\right\rVert_{\psi}\leq 1}\min_{i}\left\langle a_{i},v\right\rangle.$

This maximizer is unique for the smoothed geometry.
```

> [!notation]
> - $u$ — the maximum-margin direction of the mirror geometry: the direction in the unit ball of the mirror norm with the largest smallest training margin.
> - $\gamma_\psi$ — the maximum margin of the mirror geometry: the smallest training margin that a separator of mirror norm at most one achieves.
> - $v$ — a candidate separator in the maximization that defines the direction and the margin.
> - $\psi$ — the smoothed mirror potential of [[Absolutely homogeneous smoothed mirror potential]], whose $L$-th root is the norm; the margin loss of [[Smooth decreasing loss with an exponential tail]] and [[Exponential loss]] is not meant here.

## Remarks

- The Euclidean norm is the special case in which the direction is the [[maximum-margin classifier|maximum-margin classifier's]]: the definition generalizes it from one norm to the norm of any mirror geometry.
- Only the direction of $u$ decides the classifier; the constraint $\lVert v \rVert_\psi \le 1$ fixes its scale, and the margin $\gamma_\psi$ is the smallest training margin the unit ball of the norm allows.
- The source defines the margin with the signed data vectors, which it writes `a_i` for the label times the input; this note keeps the labels and the sign apart, as [[Maximum-margin classifier]] does.
