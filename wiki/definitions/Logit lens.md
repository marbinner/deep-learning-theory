---
type: definition
kind: procedure
summary: Reading a next-token distribution out of the hidden state at an intermediate layer of a transformer by applying the model's own last layer normalization and unembedding to it, with the later layers left out.
source: "[[belrose2023tuned]]"
locator: "Section 2, Eqs. (2)–(4)"
review: draft
---

A transformer's layer $\ell$ adds its output to the [[Residual connection|residual stream]], so that the hidden state after layer $\ell$ is

$$h_\ell = h_{\ell-1} + F_\ell(h_{\ell-1}),$$

with $h_0$ the input embedding. The model's logits for the next token $v$ of the vocabulary are read from the final state $h_L$ through the layer normalization $\operatorname{LN}$ that precedes the unembedding and the unembedding $g(v)$ of the [[Softmax language model]]. The **logit lens** applies that same read-out to the state after an earlier layer and sets to zero the residual updates of the layers after $\ell$:

$$q_\ell(v \mid x) \propto \exp\bigl(\operatorname{LN}(h_\ell(x))^\top g(v)\bigr),$$

so that $q_\ell$ is the distribution over the vocabulary that the model would give if no later layer changed its state. At the last layer the lens is the model, so $q_L$ is the model's own distribution over the next token. The method trains nothing: the normalization and the unembedding are the model's own, and the hidden state is the one the model computes on the input $x$.

```quote
Applying Equation 1 recursively, the output logits $\mathcal{M}_{>\ell}$ can be written as a function of an arbitrary hidden state $\boldsymbol{h}_{\ell}$ at layer $\ell$: [...] The logit lens consists of setting the residuals to zero:
```

> [!notation]
> - $h_\ell$ — the hidden state of the residual stream after layer $\ell$ on an input, with $h_0$ the input embedding.
> - $\operatorname{LN}$ — the layer normalization that the model applies to a hidden state before its unembedding.
> - $q_\ell(v \mid x)$ — the distribution over the vocabulary that a lens assigns to the next token at layer $\ell$ on the input $x$.

## Remarks

- The method is due to nostalgebraist (2020), as [[belrose2023tuned]] and [[halawi2023overthinking]] both record; this note takes its statement from [[belrose2023tuned]], which also states the extension that keeps the last transformer layer in the read-out.
- The source counts the layers the other way: it writes $h_\ell$ for the state before layer $\ell$'s update, with $h_{\ell+1} = h_\ell + F_\ell(h_\ell)$ and the later updates summed from $\ell$ to $L$ (its Eqs. 1 and 2). Its plain logit lens (Eq. 3) therefore leaves out the update of layer $\ell$ and of every layer after it, among them the last transformer block's, and its Eq. (4) is the variant that adds the last block's update back. The source reports both variants: it leaves the last layer out for GPT-2, GPT-NeoX-20B, OPT and Pythia, keeps it for GPT-Neo, and evaluates BLOOM under both (Section 3, Implementation details). This note counts the state after layer $\ell$, so its $q_L$ is the model.
- The source writes the hidden state as `\boldsymbol{h}_{\ell}`, the read-out as `\mathrm{LayerNorm}` and the unembedding matrix as `W_{U}`; here $g(v)$ is the row of that matrix for the token $v$, from [[Softmax language model]], so that $\operatorname{LN}(h_\ell(x))^\top g(v)$ is the logit of $v$.
- The logit lens is designed for the pre-layer-norm transformer, whose layers add their output to a state that every later layer reads; the source says that this architecture is more unambiguously iterative and far more common than the post-layer-norm one among state-of-the-art models.
- Read over the layers, the lens gives the sequence $(q_1, \dots, q_L)$, the [[Prediction trajectory]].
