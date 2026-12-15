---
type: result
summary: Post-train quantization costs more loss the more tokens a model was trained on and less the larger it is, so past a critical data size more pretraining raises the loss of a model that will be quantized.
rigor: empirical
provenance: published
source: "[[kumar2024scaling]]"
locator: "Section 3.1, Eq. (2); Appendix E.1, Eq. (13)"
assumes: ["[[Dolma]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[Post-training quantization]]"]
architectures: ["[[Transformers]]"]
quantity: ["[[Post-train quantization degradation]]"]
about: ["[[Scaling laws for precision]]"]
unreported: [initialization]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a model of $p$ parameters be trained on $n$ tokens in 16 bits and then quantized after training to $P_{\mathrm{post}}$ bits, so that its loss changes by the [[Post-train quantization degradation]] $\delta_{\mathrm{PTQ}}$. The degradation grows with the number of tokens and falls with the number of parameters,

$$\delta_{\mathrm{PTQ}}(p, n, P_{\mathrm{post}}) = C_{\mathrm{T}} \, \frac{n^{\gamma_{\mathrm{n}}}}{p^{\gamma_{\mathrm{p}}}} \exp\left(-\frac{P_{\mathrm{post}}}{\gamma_{\mathrm{post}}}\right),$$

with $C_{\mathrm{T}}$, $\gamma_{\mathrm{n}}$, $\gamma_{\mathrm{p}}$ and $\gamma_{\mathrm{post}}$ positive fitted constants. The two exponents are close in value, so the degradation is approximately a power law in the token-to-parameter ratio $n/p$, and it rises exponentially as the precision is lowered. Since the loss at the end of pretraining falls with more tokens while the degradation rises, there is a number of pretraining tokens beyond which more tokens raise the loss of the model that will be quantized. The source calls this the critical data size, and says that it grows with the precision and with the parameter count, so that it is far beyond any practical data budget at commonly used precisions such as 8 bits, while on overtrained models the effect becomes non-trivial around 5 bits and dominant below that.

```quote
We find that the degradation $\delta_{\text{PTQ}}$ increases in training data size across all model sizes, but that for a fixed dataset size larger models incur a smaller degradation. We additionally observe that $\delta_{\text{PTQ}}$ increases exponentially as we decrease the precision we quantize to. Based on these observations we model $\delta_{\text{PTQ}}$ as taking the form: $$\delta_{\text{PTQ}}(N,D,P_{\text{post}})=C_{T}\left(\frac{D^{\gamma_{D}}}{N^{\gamma_{N}}}\right)e^{-P_{\text{post}}/\gamma_{\text{post}}}$$ where $C_{T},\gamma_{D},\gamma_{N},\gamma_{\text{post}}$ are positive fitted constants. As we find the fitted values of $\gamma_{D}$ and $\gamma_{N}$ to be similar (see Appendix K for numerical values), we can think of this as an approximate power law in the token/parameter ratio $D/N$. [...] This finding implies that for models that will be post-train quantized, there exists an amount of pretraining data beyond which additional data is actively harmful to performance at inference-time (see top-left, Figure 2). This can be defined as the point where additional data increases post-train degradation more than it decreases loss during pretraining.
```

> [!notation]
> - $C_{\mathrm{T}}$ — the fitted prefactor of the post-train quantization degradation.
> - $\gamma_{\mathrm{n}}$ — the fitted exponent of the number of training tokens in the degradation.
> - $\gamma_{\mathrm{p}}$ — the fitted exponent of the parameter count in the degradation.
> - $\gamma_{\mathrm{post}}$ — the fitted constant that sets how fast the degradation falls as the precision of the quantized model rises.

## Method

The models are the OLMo-style transformers of the source, 30, 60, 110 and 220 million non-embedding parameters, trained on the common-crawl split of [[Dolma]] for 1.5, 3, 6, 13 or 26 billion tokens in BF16, with the hyperparameters of Appendix A. Each trained model is post-train quantized with GPTQ to several precisions, and the degradation is the validation loss of the quantized model less the validation loss of the model at the end of pretraining. The law is a fit of that degradation over all the runs and precisions, with $R^2 = 0.97$ over the fitted points; the source replicates its scaling with AWQ and with round-to-nearest quantization, and with a linear learning-rate schedule on its smallest model (Section 3.1, Appendix F, Appendix G). The critical data size is obtained by equating the derivative of the degradation in $n$ with that of the loss in $n$ and solving for $n$ (Appendix E.1, Eq. (13)).

## Remarks

- The source's fitted exponents are `gamma_D = 0.5068` and `gamma_N = 0.3439`, and it notes that their closeness is what makes the degradation approximately a power law in the token-to-parameter ratio (Appendix K, Table 2).
- The source says that the critical data size explodes as the precision rises, so that a truly unreasonable amount of data is required for longer pretraining to be harmful at commonly used precisions such as 8 bits, while the effect becomes non-trivial around 5 bits for overtrained models and dominant below that (Appendix E.1).
- The intuition the source offers is that a model trained on more data compresses more information into its weights, so that a perturbation of the weights by quantization costs more loss, all else equal; it calls the argument speculative and discusses sharpness and hierarchical learning as possible mechanisms (Section 3.1, Appendix H).
- The degradation is measured with weight-only quantization and with the loss on the validation data of the corpus the model was trained on; the statement says nothing about quantization of activations or the key-value cache, which is the subject of [[Models trained in lower precision degrade less under post-train quantization]].
