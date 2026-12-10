---
type: definition
kind: procedure
summary: Reading a next-token distribution out of an intermediate hidden state through a per-layer affine transformation fitted so that the result matches the model's own final-layer distribution.
source: "[[belrose2023tuned]]"
locator: "Section 3, Eqs. (8)–(9)"
review: draft
---

The **tuned lens** keeps the read-out of the [[Logit lens|logit lens]] and replaces the hidden state at layer $\ell$ with an affine image of it, fitted separately for every layer:

$$q_\ell(v \mid x) \propto \exp\bigl(\operatorname{LN}(A_\ell h_\ell(x) + c_\ell)^\top g(v)\bigr),$$

where the matrix $A_\ell$ and the shift $c_\ell$ are chosen to make $q_\ell$ as close to the model's own distribution $q_L$ as the affine map allows,

$$\min_{A_\ell,\,c_\ell} \mathbb{E}_x \operatorname{KL}\bigl(q_L(\cdot \mid x) \,\lVert\, q_\ell(\cdot \mid x)\bigr),$$

with the model frozen and the expectation over held-out text. The pair $(A_\ell, c_\ell)$ is the **translator** of layer $\ell$. It is initialized to the identity transformation, so that the tuned lens starts as the logit lens at every layer.

```quote
One simple, general way to correct for drifting covariance is to introduce a learnable change of basis matrix $A_{\ell}$, which learns to map from the output space of layer $\ell$ to the input space of the final layer. We have now arrived at the tuned lens formula, featuring a learned affine transformation for each layer: [...] We refer to $(A_{\ell},\mathbf{b}_{\ell})$ as the translator for layer $\ell$. [...] We train the translators to minimize KL between the tuned lens logits and the final layer logits:
```

> [!notation]
> - $A_\ell$ — the translator matrix of layer $\ell$: the change of basis that maps a hidden state of layer $\ell$ to the input space of the final layer.
> - $c_\ell$ — the shift of the translator of layer $\ell$.

## Remarks

- The source writes the shift as `\mathbf{b}_{\ell}` and the affine map as `A_{\ell}\boldsymbol{h}_{\ell}+\mathbf{b}_{\ell}`; it calls the layer normalization before the unembedding `\mathrm{LayerNorm}` and the unembedding matrix `W_{U}`.
- The loss is a distillation loss that uses the final layer distribution as a soft label, which the source says keeps the probe from learning information beyond what the model has learned, a problem when a probe is trained on ground-truth labels instead.
- Because the map is affine and fitted by gradient descent, the tuned lens costs one training run per model, unlike the logit lens, which trains nothing; the source reports that a full set of translators trains in under an hour on one node, and publishes fitted lenses for the models it evaluates.
- The source's Eq. (7) is the special case in which only a learned constant is added to the hidden state, which it calls the debiased logit lens.
