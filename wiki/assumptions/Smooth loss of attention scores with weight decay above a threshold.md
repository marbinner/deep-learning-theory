---
type: assumption
summary: The loss is a smooth function of the attention scores with derivatives of polynomial growth, and the weight decay on the trained matrices is larger than a constant that does not depend on the token dimension.
axis: objective
source: "[[xu2026highdimensional]]"
locator: "Assumption 2, items 1 and 4"
review: draft
---

The loss on one sequence is a function of the scores of an [[Attention-indexed model|attention-indexed model]]. It has at least four continuous derivatives, and the loss and these derivatives grow at most polynomially. To it is added the weight decay $\frac{\lambda}{2d}\sum_k\lVert W_k\rVert_{\mathrm F}^2$, with the sum over the trained matrices $W_k$: the factors of the attention matrices, or these matrices themselves if they are trained directly. The strength $\lambda$ is larger than a threshold. The threshold does not depend on the token dimension $d$, but it depends on the loss, on the numbers of tokens and of attention matrices, on the covariance of the tokens and on the size of the weights at initialization.

```quote
The loss function $\mathcal{L}:\mathbb{R}^{L\times L\times K}\to\mathbb{R}$ is four times continuously differentiable. $\mathcal{L}$ and its derivatives up to the fourth order have at most polynomial growth. [...] The regularization is sufficiently large, i.e., $\gamma>\gamma_{*}(C_{0},\mathcal{C},\mathcal{L},K,L)$ for some $\gamma_{*}$ independent of $d$.
```

> [!notation]
> - $\lVert\cdot\rVert_{\mathrm F}$ — the Frobenius norm.

## Remarks

- The source uses the weight decay to keep the spectra of the weights bounded and to prevent a blow-up in finite time. It says that a bound on the operator norms assumed in advance would do as well, and that its simulations stay bounded without weight decay (remark after Assumption 2).
- The source gives no value for the threshold.
- The source writes $\lambda$ as `γ`.
