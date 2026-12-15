---
type: result
summary: In sparse feature circuits on Pythia-70M and Gemma-2-2B, removing the SAE error nodes severely disrupts the model and curtails its maximum performance, while the error terms themselves are causally relevant to the model's behavior.
rigor: empirical
provenance: published
source: "[[marks2024sparse]]"
locator: "Sections 2 and 3.2"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
about: ["[[Causal cost of reconstruction error]]"]
review: draft
---

Sparse feature circuits view the model's computation as a graph whose nodes are the sparse feature activations of the autoencoder and its error terms — the part of an activation the autoencoder does not reconstruct — and measure each node's indirect effect on the model's output. On Pythia-70M and Gemma-2-2B, for four subject-verb agreement tasks, the paper finds that removing the residual stream SAE error nodes from such circuits severely disrupts the model and curtails its maximum performance, while removing the error nodes inside the attention and MLP blocks is less disruptive; and it finds that task performance can be eliminated by ablating only a few nodes of the feature circuits even when all SAE error terms are left in place. The error terms — the reconstruction error of the autoencoder — are thus part of the computation the circuits implicate, not a negligible remainder.

> [!notation]
> - $a$ — an activation vector of the model, the input the autoencoder reconstructs.
> - $\hat a$ — the reconstruction of $a$ by the sparse autoencoder.
> - $\varepsilon$ — the error term of the reconstruction, $a - \hat a$.

```quote
Rather than discard the error terms ${\bm{\epsilon}}$ for the purposes of circuit discovery, our methods handle them gracefully by incorporating them into our sparse feature circuits; this gives a principled decomposition of model behaviors into contributions from interpretable features and error components not yet captured by our SAEs. [...] Unsurprisingly, we find that removing residual stream SAE error nodes severely disrupts the model and curtails its maximum performance; removing MLP and attention error nodes is less disruptive.
```

## Method

An autoencoder decomposes an activation $a$ into a sparse sum of unit-norm feature directions and an error term $\varepsilon = a - \hat a$. The method treats both the feature activations and the error terms as nodes of the model's computation graph: the forward pass carries the reconstruction plus the error term, which is numerically the original activation, the stop gradient on the error terms keeps the gradients of the feature activations from vanishing, and a pass-through gradient keeps the computation upstream of the autoencoder exact. Each node's approximate indirect effect on a metric $m$ of the model's output (attribution patching or integrated gradients) is computed on contrastive pairs of inputs, averaging over the dataset. The circuits are evaluated for faithfulness and completeness on held-out contrastive pairs not used to discover them; the ablation study removes the error nodes of the residual stream, or the error nodes inside the attention and MLP blocks, and measures the effect on the model's performance. The autoencoders are trained on random text from The Pile for about 2 billion tokens with an $\ell_1$-penalized reconstruction loss.

## Remarks

The statement is about the causal role of the error terms in the circuits the paper discovers on two language models and four agreement tasks, not a claim that every reconstruction error matters for every behavior. The paper says that SAE error nodes are high-dimensional and coarse-grained and cannot be fairly compared to neurons, and it measures the disruption of removing them, not a bound on the change in behavior of substituting the reconstruction. The source writes the activation as `$\mathbf{x}$` and the error term as `$\bm{\epsilon}$`; this note writes them $a$ and $\varepsilon$. The evidence is for Pythia-70M and Gemma-2-2B at the sizes and tasks above.