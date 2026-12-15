---
type: result
summary: The degradation from post-train quantization is the product of a factor that grows with the tokens per effective parameter and a factor that falls as training precision approaches inference precision, and the second dominates.
rigor: empirical
provenance: published
source: "[[kumar2024scaling]]"
locator: "Section 5, Eqs. (8), (9) and (10), Figure 7"
assumes: ["[[Dolma]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[Post-training quantization]]"]
architectures: ["[[Transformers]]"]
uses: ["[[Precision-effective parameter count]]"]
quantity: ["[[Post-train quantization degradation]]"]
about: ["[[Scaling laws for precision]]"]
unreported: [initialization]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a model be trained with its weights, activations and key-value cache at $P_{\mathrm{w}}$, $P_{\mathrm{a}}$ and $P_{\mathrm{kv}}$ bits and then quantized for inference to $P_{\mathrm{post}}$ bits, with $P_{\mathrm{post}}$ below each of the three. Its [[Post-train quantization degradation]] is the product of two factors,

$$\delta_{\mathrm{PTQ}} = C_{\mathrm{T}} \exp\left(-\frac{P_{\mathrm{post}}}{\gamma_{\mathrm{post}}}\right) \frac{n^{\gamma_{\mathrm{n}}}}{p_{\mathrm{eff}}^{\gamma_{\mathrm{p}}}} \left[1 - \exp\left(-C_{\mathrm{w}} (P_{\mathrm{w}} - P_{\mathrm{post}})\right)\right]\left[1 - \exp\left(-C_{\mathrm{a}} (P_{\mathrm{a}} - P_{\mathrm{post}})\right)\right]\left[1 - \exp\left(-C_{\mathrm{kv}} (P_{\mathrm{kv}} - P_{\mathrm{post}})\right)\right],$$

with $C_{\mathrm{T}}$, $C_{\mathrm{w}}$, $C_{\mathrm{a}}$, $C_{\mathrm{kv}}$, $\gamma_{\mathrm{post}}$, $\gamma_{\mathrm{n}}$ and $\gamma_{\mathrm{p}}$ positive and fitted, and $p_{\mathrm{eff}}$ the [[Precision-effective parameter count]] at the training precisions. The factor $n^{\gamma_{\mathrm{n}}}/p_{\mathrm{eff}}^{\gamma_{\mathrm{p}}}$ is the overtraining effect: it grows with the number of tokens and falls with the effective parameter count, as in [[Post-train quantization degradation grows with the token-to-parameter ratio]]; the exponential in $P_{\mathrm{post}}$ is the precision term of that law. Each of the three bracketed factors is the robustification effect of one part of the model: it is small when the training precision of that part is close to the inference precision and rises to one as the gap widens. The degradation is defined to be zero when the two precisions are equal.

In the fitted runs the robustification effect is the larger of the two, so a model trained in lower precision degrades less when it is quantized: the smaller effective parameter count raises the overtraining factor, but the smaller gap between training and inference precision lowers the robustification factors by more. The fit has $R^2 = 0.90$ over more than 1000 points, the 465 pretraining runs each quantized to several precisions.

```quote
We find two competing effects at play when predicting $\delta_{\text{PTQ}}$, but overall, models trained in lower precision are more robust to post-train quantization in the sense of incurring lower degradation. [...] Intuitively, training any of $P_{\text{w}},P_{\text{a}},P_{\text{kv}}$ in low precision forces the model to learn weights that are robust to “quantization noise,” so they degrade less under PTQ. But the reduced $N\mapsto N_{\text{eff}}$ implies that models trained in low precision will degrade more because $\delta_{\text{PTQ}}$ increases with $N^{-\gamma_{N}}$ (Section 3). We call this second effect the “overtraining” effect. In practice, the first “robustification” effect is larger, so that models trained in lower precision overall degrade less when post-train quantized. [...] This motivates modifying our initial functional form fitted in Section 3 to $$\delta_{\text{PTQ}}(N,D,P_{\text{w}},P_{\text{post}})=C_{T}e^{-P_{\text{post}}/\gamma_{\text{post}}}\underbrace{\left(\frac{D^{\gamma_{D}}}{N_{\text{eff}}^{\gamma_{N}}}\right)}_{\text{Overtraining effect}}\underbrace{[1-e^{-C_{\text{w}}(P_{\text{w}}-P_{\text{post}})}]}_{\text{Robustification effect}}$$ where $C_{\text{w}}$ is the only new fitted value.
```

> [!notation]
> - $C_{\mathrm{w}}$, $C_{\mathrm{a}}$, $C_{\mathrm{kv}}$ — fitted constants: how fast the robustification of the weights, the activations and the key-value cache saturates as the gap between training and inference precision grows.

## Method

The models are the 465 OLMo-style transformer runs of the source, each post-train quantized with GPTQ to several precisions, and the law is fitted to the degradation of every run at every precision, which is the validation loss after quantization less the validation loss at the end of pretraining. The fit includes runs in which the weights, the activations and the key-value cache are varied separately and together, and the source reports the fit quality on all of them. The source compares a fit that uses the parameter count with one that uses the effective parameter count, which it reports as the stronger (Section 5, Figure 21).

## Remarks

- The source says the two effects are in competition and that it verifies the second, the overtraining effect, by showing that the fit is better with the effective parameter count in place of the parameter count (Section 5).
- The form of Eq. (9) with the product over the three parts is the source's extension of the weight-only form; with $C_{\mathrm{w}} = 1$ and only the weights in low precision it simplifies to $C_{\mathrm{T}} (\sigma^2_{\mathrm{PTQ}} - \sigma^2_{\mathrm{tr}}) n^{\gamma_{\mathrm{n}}}/p_{\mathrm{eff}}^{\gamma_{\mathrm{p}}}$, where $\sigma^2_{\mathrm{tr}} = \exp(-P_{\mathrm{w}}/\gamma_{\mathrm{w}})$ is the training noise and $\sigma^2_{\mathrm{PTQ}} = \exp(-P_{\mathrm{post}}/\gamma_{\mathrm{post}})$ the inference noise (Section 5, Eq. (10)).
- The result is about degradation and not absolute loss: it does not say that a model trained in lower precision has a lower loss. The source's Section 5 is about the degradation, and the loss after quantization is the pretraining loss plus it.
- The post-train quantization that is measured is of the weights; the factors for the activations and the key-value cache extend the weight-only form of Eq. (8) to the training precisions of those parts and are fitted on the runs where those precisions are varied (Section 5, Eq. (9), Figure 7). The source quantizes the forward pass in integer type and notes that production low-precision training also quantizes the backward pass, which it leaves to future work (Appendix D).
