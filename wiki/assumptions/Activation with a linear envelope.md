---
type: assumption
summary: The activation is bounded in absolute value by a constant plus a constant times the absolute value of its argument.
axis: architecture
source: "[[matthews2018gaussian]]"
locator: "Definition 1"
review: draft
---

There are constants $c, c' \ge 0$ such that

$$\lvert \varphi(u) \rvert \le c + c' \lvert u \rvert \qquad \text{for every } u \in \mathbb{R}.$$

> [!notation]
> - $u$ — the argument of the activation.
> - $c, c'$ — non-negative constants in the linear bound on the activation.

## Remarks

[[matthews2018gaussian]] call this the linear envelope property and note that the sigmoid, ReLU, ELU and SeLU nonlinearities have it, while an exponential nonlinearity does not. An activation that grows faster than linearly can make the pre-activations heavy-tailed, and the central limit theorem then no longer applies.

The source writes the second constant as `m`; this wiki uses $m$ for the width, so it is $c'$ here.