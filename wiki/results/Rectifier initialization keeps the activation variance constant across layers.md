---
type: result
summary: With a rectifier the expected square of the activation is half the variance of the preactivation, so the weight variance that keeps the activation variance constant across layers is twice the inverse of the fan-in.
rigor: heuristic
provenance: published
source: "[[he2015delving]]"
locator: "Section 2.2, Eqs. (6)-(10)"
assumes: ["[[Rectified linear activation]]", "[[Independent weights with a common variance per layer]]", "[[Independent inputs with a common distribution]]"]
independent-of: [target, objective, algorithm, regime]
uses: ["[[Rectifier initialization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let a network of $L$ layers have [[Rectified linear activation|rectified linear units]], zero biases, [[Independent weights with a common variance per layer|weights that are independent with a common variance per layer]] and a symmetric distribution, and [[Independent inputs with a common distribution|inputs whose entries are independent and share a distribution]]. Then, for $l \geq 2$, the variance of the preactivation of layer $l$ obeys

$$\operatorname{Var}\bigl(z^{(l)}\bigr) = \tfrac{1}{2} n_{\mathrm{in}} \operatorname{Var}\bigl(W^{(l)}\bigr) \operatorname{Var}\bigl(z^{(l-1)}\bigr),$$

so over $L$ layers the variance is multiplied by $\prod_{l=2}^{L} \tfrac{1}{2} n_{\mathrm{in}} \operatorname{Var}(W^{(l)})$. The product is one, and the activation variance is then the same in every layer, when $\operatorname{Var}(W^{(l)}) = 2/n_{\mathrm{in}}$ for every layer, which is the [[Rectifier initialization]].

> [!notation]
> - $z^{(l)}$ — the preactivation of layer $l$: the argument of the activation, for one unit of the layer.

```quote
With $L$ layers put together, we have:

$$\emph{Var}[y_{L}]=\emph{Var}[y_{1}]\left(\prod_{l=2}^{L}\frac{1}{2}n_{l}\emph{Var}[w_{l}]\right).$$

(9)

This product is the key to the initialization design. A proper initialization method should avoid reducing or magnifying the magnitudes of input signals exponentially. So we expect the above product to take a proper scalar (e.g., 1). A sufficient condition is:

$$\frac{1}{2}n_{l}\emph{Var}[w_{l}]=1,\quad\forall l.$$
```

## Derivation

The source derives it in Section 2.2, Eqs. (6)–(10). A preactivation is a sum of $n_{\mathrm{in}}$ terms $W^{(l)}_{ij} x^{(l)}_j$, so its variance is $n_{\mathrm{in}} \operatorname{Var}(W^{(l)}) \mathbb{E}[(x^{(l)})^2]$ under independence. The step that the rectifier changes is the expected square of the activation: with a symmetric weight distribution and zero biases the preactivation of the layer below has zero mean and a symmetric distribution, so the rectifier zeroes half of it and $\mathbb{E}[(x^{(l)})^2] = \tfrac{1}{2}\operatorname{Var}(z^{(l-1)})$. The factor one half is what doubles the weight variance relative to the linear case.

## Remarks

- The source writes `y_l` for the preactivation of layer `l` and `x_l` for its activation, `n_l = k^2 c` for the number of connections of a response and `w_l` for a weight; this note writes $z^{(l)}$, $n_{\mathrm{in}}$, $W^{(l)}$ and $x$ in the wiki's notation.
- The source is explicit that the expected square of an activation is not its variance unless its mean is zero, and that the activation of a rectifier does not have zero mean (Section 2.2); the factor one half is the step at which the two differ.
- The recursion starts at the second layer, and the source's product over layers runs from the second (Section 2.2, Eq. (9)); the first preactivation is built from the input, whose expected square the source takes as given.
- The backward pass gives the same variance from a different count, with the fan-out in place of the fan-in. The source states both and argues that either suffices, because the ratio of the two products is a ratio of channel counts that is not small in the designs it uses (Section 2.2, Eqs. (11)–(14)).
- The condition is sufficient and not necessary: it makes the product one layer by layer, which is what keeps the variance from growing or shrinking exponentially with the depth, and the source says so.
- The argument assumes that the weights are symmetric around zero, so that half of every preactivation is negative, and, in the backward pass, that the derivative of the rectifier is independent of the gradient that passes through it. It is not a theorem about a trained network.
