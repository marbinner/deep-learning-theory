---
type: assumption
summary: Training visits fresh examples of a noisy linear target whose inputs have independent, identically distributed entries of mean zero and variance one, with all moments finite.
axis: [data, target]
source: "[[wang2017scaling]]"
locator: "Section I, Example 1"
implies: ["[[Isotropic features with independent entries]]"]
models: ["[[Linear regression]]"]
review: draft
---

At step $t$ a fresh example $(x_t, y_t)$ arrives with

$$y_t = \frac{1}{\sqrt d} \, x_t^\top w^\star + \varepsilon_t ,$$

where $w^\star \in \mathbb{R}^d$ is fixed, the entries of all the inputs $x_t \in \mathbb{R}^d$ are independent and identically distributed with mean zero and variance one, the noise terms $\varepsilon_t$ are independent of them and of each other with mean zero and variance $\sigma^2$, and all moments of the entries and of the noise are finite.

```quote
Here, we assume that the sensing vectors (or linear regressors) $\boldsymbol{a}_{k}\overset{\text{def}}{=}[a_{k}^{1},a_{k}^{2},\ldots,a_{k}^{n}]^{T}$ consist of random elements $\left\{a_{k}^{i}\right\}$ that are i.i.d. over both $i$ and $k$. The noise terms $\left\{w_{k}\right\}$ in (1) are also i.i.d. random variables, independent of $\left\{a_{k}^{i}\right\}$. We further assume that $\mathbf{E}a_{k}^{i}=\mathbf{E}w_{k}=0$, $\mathbf{E}(a_{k}^{i})^{2}=1$, $\mathbf{E}(w_{k})^{2}=\sigma^{2}$, and that all higher-order moments of $a_{k}^{i}$ and $w_{k}$ are finite.
```

> [!notation]
> - $w^\star$ — the weight vector that generates the labels.
> - $\varepsilon_t$ — the label noise of the example at step $t$, of variance $\sigma^2$.

## Remarks

- Nothing beyond the moments is asked of the distribution of the entries.
- The source writes the dimension `n`, the inputs `a_k` and the target `ξ`.
