---
type: assumption
summary: The sparse autoencoder is trained to reconstruct the activation vector it is given, so its target is the input itself and its loss is the squared reconstruction error plus a sparsity term.
axis: target
source: "[[chanin2024absorption]]"
locator: "Appendix A.2, Hypotheses H3 and H4"
uses: ["[[Sparse autoencoder (definition)]]"]
review: draft
---

The sparse autoencoder is trained on activation vectors of another model, with no labels: the target of the reconstruction is the input activation $a$ itself, and the loss is the mean squared error $\mathbb{E}\lVert a - \hat a \rVert^2$, together with a term that makes the latent activations sparse.

```quote
The SAE reconstructs an input $h$ as $\hat{h}=f_{\phi}(h)$. The reconstruction is $\hat{h}=W_{d}z$, where $z=\text{ReLU}(W_{e}h)$. No bias terms are used. [...] The total loss is $\mathcal{L}=\mathcal{L}_{\text{rec}}+\lambda\mathcal{L}_{\text{sp}}$, where $\lambda>0$. $\mathcal{L}_{\text{rec}}=\mathbb{E}_{h\sim\mathcal{D}}\left[\|h-\hat{h}\|_{2}^{2}\right]$. $\mathcal{L}_{\text{sp}}=\mathbb{E}_{h\sim\mathcal{D}}\sum_{i}|z_{i}|$.
```

## Remarks

This is what makes an autoencoder an autoencoder, and it is why an empirical finding about a dictionary is a finding about how one model's activations are reconstructed rather than about a task: there is no target function and no label noise to condition on.

The source states the loss in the proof of its toy result, for a sparse autoencoder without biases, and states the same reconstruction in its Section 2 for the autoencoders it trains on a language model. The statement above is the general form; the proof of [[Absorption lowers the sparse autoencoder loss for hierarchical features]] uses the source's version without biases.
