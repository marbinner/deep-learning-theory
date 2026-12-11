---
type: result
summary: "On the Gemma-2-2B suite, lower $L_0$ (higher sparsity) helps automated interpretability while higher $L_0$ (lower sparsity) helps loss recovered, RAVEL and targeted probe perturbation, and no single $L_0$ is best for every metric."
rigor: empirical
provenance: published
source: "[[karvonen2025saebench]]"
locator: "Section 4.3"
assumes: ["[[Residual stream activations of Gemma-2-2B]]", "[[Next-token prediction on text]]", "[[Sparse autoencoders are trained with a sparsity penalty]]", "[[The decoder is initialized to the transpose of the encoder]]"]
unreported: [algorithm]
architectures: ["[[Transformers]]"]
quantity: ["[[Loss recovered]]"]
about: ["[[Evaluating sparse autoencoders]]"]
review: draft
---

On the Gemma-2-2B suite of sparse autoencoders, the metrics disagree about the best expected number of active latents $L_0$. A lower $L_0$, which is a higher sparsity, often improves the [[automated interpretability score]]. A higher $L_0$ improves [[loss recovered]], RAVEL and targeted probe perturbation, and reduces feature absorption. Sparse probing and spurious correlation removal are sometimes best at a moderate $L_0$. The paper reports that no single $L_0$ is optimal for all tasks, and calls $L_0 \in [50,150]$ a reasonable compromise.

```quote
Lower $L_{0}$ (higher sparsity) often helps human interpretability. [...] Higher $L_{0}$ yields better reconstruction fidelity, RAVEL and targeted probe perturbation scores, and reduced feature absorption. [...] Moderate $L_{0}$ sometimes balances these trade-offs or even performs best on certain metrics like sparse probing and spurious correlation removal. In other words, no single $L_{0}$ is optimal for all tasks. However, a moderate $L_{0}\in[50,150]$ strikes a reasonable balance between our various metrics.
```

## Method

The suite is the one of [[The sparsity-fidelity frontier does not reliably indicate sparse autoencoder performance on downstream tasks]]: over 200 sparse autoencoders of seven architectures at widths of 4k, 16k and 65k latents, trained on the Pile, and evaluated on the residual stream of Gemma-2-2B at layer 12. The paper sweeps a wider range of sparsity levels than the usual range of 20 to 200, up to 1000, and compares the eight metrics across it. The interpretability score is the automated score of [[Automated interpretability score]], which the paper calls human interpretability in this comparison. The paper also trains a Pythia-160M suite, but its main comparisons and the sparsity trends reported here are on Gemma-2-2B.

## Remarks

The statement is about the direction in which each metric moves with $L_0$, not about the size of the change, which the paper reports in its Figure 20. The paper says that a moderate $L_0$ between 50 and 150 balances the metrics, but that the balance depends on the application. The evidence is for the Gemma-2-2B suite and the architectures in it.
