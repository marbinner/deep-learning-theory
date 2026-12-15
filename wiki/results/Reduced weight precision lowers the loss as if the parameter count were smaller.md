---
type: result
summary: The loss of a model whose weights are quantized during training follows the parameter-count scaling law with a saturating function of the weight precision in place of the parameter count.
rigor: empirical
provenance: published
source: "[[kumar2024scaling]]"
locator: "Section 4.1, Eq. (3), Figure 3"
assumes: ["[[Dolma]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[Quantization-aware training]]"]
architectures: ["[[Transformers]]"]
uses: ["[[Precision-effective parameter count]]"]
quantity: ["[[Precision-effective parameter count]]"]
about: ["[[Scaling laws for precision]]"]
unreported: [initialization]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a model of $p$ parameters be trained on $n$ tokens with its weights quantized to $P_{\mathrm{w}}$ bits during the forward pass and its activations and key-value cache at high precision, which is [[Quantization-aware training]]. Its loss is the law of [[Neural scaling laws]] with the parameter count replaced by the [[Precision-effective parameter count]],

$$R(p, n, P_{\mathrm{w}}) = E + A_{\mathrm{p}} \left[p\left(1 - \exp\left(-\frac{P_{\mathrm{w}}}{\gamma_{\mathrm{w}}}\right)\right)\right]^{-\alpha} + A_{\mathrm{n}} \, n^{-\beta},$$

with $E$, $A_{\mathrm{p}}$, $A_{\mathrm{n}}$, $\alpha$, $\beta$ and $\gamma_{\mathrm{w}}$ positive and fitted. A model of fewer parameters at a higher weight precision therefore reaches the same loss as a larger model at a lower precision, and the rate at which parameters can be exchanged for bits is large at low precision and saturates at about 6 or 7 bits per weight: beyond that, the effective parameter count is close to the parameter count and further bits buy little.

```quote
We observe that the bit precision of the weights can be traded off for the number of parameters, i.e., a model with smaller $N$ but larger $P_{\text{w}}$ can achieve the same loss as a model with larger $N$ but smaller $P_{\text{w}}$. Additionally, we find that the gains from increasing the bit precision of the weights are large at lower precisions but saturate at higher precisions (typically around 6-7 bits per weight). [...] In line with the empirical trends in Figure 3, we find the best fit for the tradeoff between weight precision and parameters is $N_{\text{eff}}(N,P_{\text{w}})=N(1-e^{-P_{\text{w}}/\gamma_{\text{w}}})$, where $\gamma_{\text{w}}$ is a fitted constant measuring the sensitivity of model weights (alternative fits explored in Appendix K).
```

> [!notation]
> - $E$ — the irreducible loss: the value that the fitted law approaches as both sizes grow.
> - $A_{\mathrm{p}}$ — the fitted prefactor of the parameter term.
> - $A_{\mathrm{n}}$ — the fitted prefactor of the data term.
> - $\alpha$ — the fitted exponent of the precision-effective parameter count.
> - $\beta$ — the fitted exponent of the number of training tokens.

## Method

The models are the OLMo-style transformers of the source, from 30 to 220 million non-embedding parameters, all trained on 13 billion tokens of the common-crawl split of [[Dolma]], with the weight precision swept over eight values from 3 to 12 bits and the activations and key-value cache at high precision. The law is fitted to the final validation loss of all the runs, and the source draws its IsoLoss contours by interpolating the measured losses linearly between the grid points. The source ties $\alpha = \beta$ in its fits and reports the fit on held-out data as well as on the fitted points (Appendix C, Appendix K).

## Remarks

- The source writes the parameter count as `N`, the number of tokens as `D`, the weight precision as `P_w`, and the two prefactors as `A` and `B`; this note writes them $p$, $n$, $P_{\mathrm{w}}$, $A_{\mathrm{p}}$ and $A_{\mathrm{n}}$, because $B$ is the batch size in this wiki.
- The fitted constants are `A = 4.299e3`, `alpha = 0.4965`, `B = 1.806e4`, `E = 2.7648` and `gamma_w = 2.6745` (Appendix K, Table 2). The source says the constants depend on the architecture and the dataset and are unlikely to be useful elsewhere; the trend is the finding (Section 2.2, Appendix K).
- The source compares this form with others: a power law in the precision alone makes the fitted prefactors blow up, and a form with an effective data size as well fits slightly better with one more constant (Appendix C, Table 1).
- The result is about the weights; the activations and the key-value cache have factors of the same form with their own constants, and the three multiply in the [[Precision-effective parameter count]] (Section 4.2).
- The precision here is that of integer quantization of the forward pass; the source fits the same form to floating-point runs, with a different constant (Appendix N).
