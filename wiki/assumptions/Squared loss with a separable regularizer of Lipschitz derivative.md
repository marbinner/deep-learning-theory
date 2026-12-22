---
type: assumption
summary: A linear predictor is trained on the squared loss plus a sum over the weights of one function, scaled by one over the dimension, whose derivative is Lipschitz.
axis: objective
source: "[[wang2017scaling]]"
locator: "Section I, Eqs. (2)–(4); Section II-B"
models: ["[[Linear regression]]"]
review: draft
---

The weights $w \in \mathbb{R}^d$ are trained on the squared loss of each example with the regularizer $\frac1d \sum_{i=1}^{d} q(w_i)$. The function $q$ of one weight is the same for all weights, and its derivative $r = q'$ is Lipschitz.

```quote
where $m$ is the total number of data points used in the regression, $x^{i}$ denotes the $i$th element of $\boldsymbol{x}$, and $\Phi(x)$ is a 1-D function providing a separable regularization term. [...] The requirement that $\varphi(x)$ be a Lipschitz function is due to limitations of our current proof techniques.
```

> [!notation]
> - $q$ — the regularizer of one weight.
> - $r$ — the derivative of $q$, which pulls a weight towards smaller $q$.

## Remarks

- An $\ell_2$ penalty is an example. The absolute value is not, because its derivative jumps at zero; the source reports that simulations agree with its theorem for that penalty too (footnote 2).
- No regularizer, $r = 0$, is included.
