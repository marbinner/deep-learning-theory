---
type: result
summary: The non-saturating generator's minibatch gradient is the minimax generator's sample gradients weighted by the discriminator odds (1-D_p(G(z_i)))/D_p(G(z_i)).
rigor: proved
kind: proposition
provenance: published
source: "[[eide2020sample]]"
locator: "Section 2.2, Eqs. (4) and (5)"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]"]
independent-of: [data, target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

In a [[Generative adversarial network (definition)|generative adversarial network]] trained with the [[Generative adversarial game (definition)|minimax and non-saturating objectives]], write the discriminator's probability output for a generated sample $g(z_i)$ as $D_p(g(z_i))$. For any minibatch $z_0,\ldots,z_{N-1}$, the non-saturating generator gradient is

$$\nabla_\theta J^{\mathrm{batch}}_{G_{\mathrm{NS}}}=\sum_{i=0}^{N-1}\nabla_\theta J^{\mathrm{sample}}_{G_{\mathrm{MM}}}(z_i)\,\frac{1-D_p(g(z_i))}{D_p(g(z_i))},$$

where $J^{\mathrm{sample}}_{G_{\mathrm{MM}}}(z_i)$ is the minimax objective's generator gradient for the same sample. The non-saturating objective therefore leaves each sample's gradient direction unchanged and rescales its contribution by the discriminator odds.

> [!notation]
> - $N$ — the number of samples in the minibatch.
> - $J$ — the generator objective; the superscript "batch" marks its minibatch value, "sample" one sample's term, and the subscripts $G_{\mathrm{NS}}$ and $G_{\mathrm{MM}}$ mark the non-saturating and minimax objectives.
> - $G$ — the generator map in the source's notation; the wiki writes it $g$.
> - $D$ — the discriminator; $D_p$ is its probability output and $D_l$ its pre-activation logit.

```quote
As can be seen from eq 4, the NS-GAN and MM-GAN gradients are parallel for a single sample, but with different magnitudes. Stochastic gradient descent estimates the gradient of the cost over the entire input distribution by using a number of samples (a minibatch). We can express the NS-GAN minibatch gradient in terms of the MM-GAN gradient:

$$\nabla_{\theta}J^{\text{batch}}_{G_{\text{NS}}}=\sum_{i=0}^{N-1}\nabla_{\theta}J^{\text{sample}}_{G_{\text{MM}}}(z_{i})\left[\frac{1-D_{p}(G(z_{i}))}{D_{p}(G(z_{i}))}\right]$$
```

## Remarks

- This is an algebraic identity from the chain rule for the two generator objectives; it is not a statement about which sample weighting yields lower mode loss.
- When $D_p(g(z_i))$ is close to one, the weight is small; when it is close to zero, the weight is large but the minimax gradient itself can vanish, as [[The generator's gradient vanishes as the discriminator approaches its optimum]] describes for disjoint supports.
