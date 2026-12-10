---
type: assumption
summary: The widths of the layers above the first are sent to infinity, with the weights of each scaled so that its second moment is one.
axis: regime
source: "[[radhakrishnan2022mechanism]]"
locator: "Theorem 1"
review: draft
---

The widths of the layers above the first are sent to infinity, and the weights of each layer are sampled so that their second moments are one: the output weights $a$ and the hidden weights of every layer above the first have unit second moment entry-wise, with zero mean. The statement is about the limit of the quantity of interest as these widths grow.

```quote
Suppose we sample weights $a_{k^{\prime}},W_{\ell}$ for $\ell>1$ in an i.i.d. manner so that $\mathbb{E}\left[a_{k^{\prime}}^{2}\right]=1$, $\mathbb{E}\left[W_{\ell,k^{\prime\prime}}^{2}\right]=1$, $\mathbb{E}[a_{k^{\prime}}]=0$, and $\mathbb{E}\left[W_{\ell,k^{\prime\prime}}\right]=0$. [...] $\displaystyle\frac{1}{k_{1}}W_{1}^{\top}W_{1}$ $\displaystyle=\mathbb{E}_{x}\left[\lim_{k_{2},\ldots,k_{L}\to\infty}\mathbb{E}_{a}\left[\nabla_{x}f(x){\nabla_{x}f(x)}^{\top}\right]\right]~.$
```

> [!notation]
> - $a$ — the output weight vector of the last hidden layer of the source's network; its second moment is one. The source writes the widths as `k_\ell` and the limit as $k_2, \ldots, k_L \to \infty$; this note keeps the widths in words, because the wiki reserves $m$ for widths.

## Remarks

- The limit is over the widths of the layers above the first only; the first layer keeps its finite width, and its weight matrix enters the statement scaled by the inverse of that width.
- This is the infinite-width limit of the feature-learning kind, not the neural tangent kernel limit: the weights of the layers above the first are held at their i.i.d. initialization and fixed, and the statement is an identity about the gradient of that network, averaged over the random weights of the wide layers and over the inputs.
- The condition is the regime of [[The neural feature ansatz holds for a deep ReLU network with a fixed first layer and infinite later widths]]; the source's Table 1 lists it with the gradient independence ansatz and the fixed first layer.