---
type: result
summary: On the 65k-width Gemma-2-2B suite, the ranking by the sparsity-fidelity frontier does not agree with the ranking by feature absorption, sparse probing, RAVEL or spurious correlation removal.
rigor: empirical
provenance: published
source: "[[karvonen2025saebench]]"
locator: "Section 4.1"
assumes: ["[[Residual stream activations of Gemma-2-2B]]", "[[Next-token prediction on text]]", "[[Sparse autoencoders are trained with a sparsity penalty]]", "[[The decoder is initialized to the transpose of the encoder]]"]
unreported: [algorithm]
architectures: ["[[Transformers]]"]
quantity: ["[[Loss recovered]]"]
about: ["[[Evaluating sparse autoencoders]]"]
review: draft
---

On the 65k-width Gemma-2-2B suite, the ranking of architectures by the [[sparsity-fidelity frontier]] does not agree with their ranking by downstream metrics. The benchmark has more than two hundred sparse autoencoders of seven architectures, trained at widths of 4k, 16k and 65k latents and at sparsity levels from $L_0 = 20$ to $1000$, and its Figure 2 reports the comparison at 65k width. In the low-$L_0$ regime the frontier separates the architectures, with BatchTopK best and ReLU worst, and the differences shrink as $L_0$ grows. But the Matryoshka architecture has a middling position on the frontier and the best scores on feature absorption, RAVEL, sparse probing and spurious correlation removal, and p-anneal beats Gated on absorption while Gated has the better [[loss recovered]].

```quote
The sparsity-fidelity frontier does not reliably indicate performance on downstream tasks. [...] However, these rankings don’t consistently align with performance on other metrics. For example, the Matryoshka architecture shows strong performance on SCR and feature absorption despite its middling position on the sparsity-fidelity frontier. Similarly, while p-anneal consistently outperforms Gated SAE on the absorption metric (Figure 2, lower left), Gated SAE shows superior performance on loss recovered (Figure 2, upper left).
```

## Method

SAEBench trains over 200 sparse autoencoders of seven architectures: ReLU, TopK, BatchTopK, Gated, JumpReLU, p-anneal and Matryoshka. The widths are 4k, 16k and 65k latents, and the target sparsity levels are 20, 40, 80, 160, 320 and 640 active latents, with observed values up to 1000. All are trained on the Pile for 500 million tokens, with a batch size of 2048, a context length of 1024, a learning rate of $3\times 10^{-4}$ with 1,000 warm-up steps and decay to zero over the last 20% of training, and the decoder initialized to the transpose of the encoder. The paper does not name the optimizer. The main comparisons are on Gemma-2-2B at layer 12, at a width of 65k latents; the paper also trains a Pythia-160M suite, but reports that the supervised metrics behave substantially differently there. The sparsity-fidelity frontier is measured by loss recovered; the downstream metrics are sparse probing, feature absorption, spurious correlation removal, RAVEL and targeted probe perturbation. The ranking by the frontier is read in the low-$L_0$ regime, where the architectures are separated, and compared with the ranking by each downstream metric.

## Remarks

The result is about the ranking of architectures by the frontier, not about the absolute quality of any one architecture. The paper says that the differences between architectures shrink in the middle regime of $L_0$ between 100 and 500, and that some metrics prefer sparsity levels outside the range in which the frontier is most informative. The paper also trains SAEs on Pythia-160M, but it reports that the Matryoshka advantage on SCR and the other supervised metrics does not appear there, and it focuses on Gemma-2-2B for its main comparisons (Section 4.5). The evidence is for the Gemma-2-2B suite, at the widths and sparsity levels above, not for language models generally.
