---
type: result
summary: In a rectifier network the variance of the back-propagated gradient is a product of per-layer factors set by the fan-out, and it is constant across layers when the weight variance is twice the inverse of the fan-out.
rigor: heuristic
provenance: published
source: "[[he2015delving]]"
locator: "Section 2.2, Eqs. (11)-(14)"
assumes: ["[[Rectified linear activation]]", "[[Independent weights with a common variance per layer]]"]
independent-of: [data, target, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let a network of $L$ layers have [[Rectified linear activation|rectified linear units]], zero biases, and [[Independent weights with a common variance per layer|weights that are independent with a common variance per layer]] and a symmetric distribution. Then the variance of the gradient of the loss with respect to the activation of layer $l-1$, which is the input of layer $l$, is

$$\operatorname{Var}\bigl(\nabla_{h^{(l-1)}} \ell\bigr) = \tfrac{1}{2} n_{\mathrm{out}} \operatorname{Var}\bigl(W^{(l)}\bigr) \operatorname{Var}\bigl(\nabla_{h^{(l)}} \ell\bigr),$$

where $n_{\mathrm{out}}$ is the fan-out of layer $l$: its number of outputs, which is its number of units, and so the number of rows of $W^{(l)}$. Over the $L$ layers the variance is multiplied by $\prod_{l=2}^{L} \tfrac{1}{2} n_{\mathrm{out}} \operatorname{Var}(W^{(l)})$, as Eq. (13) has it, which is one, and so the same at every layer, when $\operatorname{Var}(W^{(l)}) = 2/n_{\mathrm{out}}$ for every layer.

> [!notation]
> - $h^{(l)}$ — the activation of layer $l$: the vector that layer $l+1$ takes as its input, with $h^{(0)} = x$.
> - $n_{\mathrm{out}}$ — the fan-out of a layer: the number of its outputs, the number of its units; in a convolutional layer, multiplied by the spatial size of the filter.

```quote
With $L$ layers put together, we have:

$$\emph{Var}[\Delta x_{2}]=\emph{Var}[\Delta x_{L+1}]\left(\prod_{l=2}^{L}\frac{1}{2}\hat{n}_{l}\emph{Var}[w_{l}]\right).$$

(13)

We consider a sufficient condition that the gradient is not exponentially large/small:

$$\frac{1}{2}\hat{n}_{l}\emph{Var}[w_{l}]=1,\quad\forall l.$$

(14)

The only difference between this equation and Eqn.(10) is that $\hat{n}_{l}=k_{l}^{2}d_{l}$ while $n_{l}=k_{l}^{2}c_{l}=k_{l}^{2}d_{l-1}$. Eqn.(14) results in a zero-mean Gaussian distribution whose std is $\sqrt{2/{\hat{n}_{l}}}$.
```

## Derivation

The source derives it in Section 2.2, Eqs. (11)–(14). The gradient with respect to the activation of a layer is its weight matrix transposed, applied to the gradient with respect to its preactivation, so its variance is $n_{\mathrm{out}} \operatorname{Var}(W^{(l)})$ times that gradient's variance under independence. The rectifier contributes the same factor one half as in the forward pass, by a different route: the derivative of the rectifier is zero or one with equal probability and is assumed independent of the gradient that passes through it, so the gradient of the preactivation has half the variance of the gradient of the activation above it.

## Remarks

- The source writes `n̂_l = k^2 d` for the number of connections of a filter in the backward pass, where `k` is the spatial size of the filter and `d` the number of filters, and `Δx_l` for the gradient with respect to the activation; this note writes $n_{\mathrm{out}}$ and $\nabla_{h^{(l)}}\ell$.
- The product starts at the second layer: the source does not compute the gradient at the first, which is the image domain, and applies the condition of Eq. (14) to every layer all the same (Section 2.2).
- The forward and backward conditions differ only in the count: the fan-in `n_in = k^2 c` in the forward pass and the fan-out `n_out = k^2 d` in the backward pass. The source states that either condition suffices for both signals, because the ratio of the two products is a ratio of channel counts that is not small in the designs it uses (Section 2.2).
- The derivation assumes that the derivative of the rectifier is independent of the gradient that passes through it, which is an assumption about the network and not a theorem.
