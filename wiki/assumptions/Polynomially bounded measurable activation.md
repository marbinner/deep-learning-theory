---
type: assumption
summary: The activation is Lebesgue measurable and grows at most polynomially, so that the Fourier transform of a two-layer network exists as a tempered distribution.
axis: architecture
source: "[[eldan2016power]]"
locator: "Assumption 2"
review: draft
---

The activation $\varphi$ is **polynomially bounded and measurable** when it is Lebesgue measurable and there are constants $M > 0$ and $\rho > 0$ such that

$$\lvert \varphi(z) \rvert \le M\bigl(1 + \lvert z \rvert^{\rho}\bigr) \qquad \text{for every } z \in \mathbb{R} .$$

```quote
The activation function $\sigma$ is (Lebesgue) measurable and satisfies

$$|\sigma(x)|\leq C(1+|x|^{\alpha})$$

for all $x\in\mathbb{R}$ and for some constants $C,\alpha>0$.
```

> [!notation]
> - $M$ — the constant of the polynomial bound on the activation.
> - $\rho$ — the exponent of the polynomial bound on the activation.
> - $z$ — a real number.

## Remarks

- The source writes `\sigma` for the activation, `C` for $M$ and `\alpha` for $\rho$. It states the condition as a technical one, needed because the Fourier transform of a two-layer network is taken in the sense of tempered distributions, and notes that it holds for every activation in common use.
- The condition bounds the growth of the activation but not its smoothness: a threshold activation satisfies it.
