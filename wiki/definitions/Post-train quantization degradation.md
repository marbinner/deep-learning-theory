---
type: definition
kind: quantity
summary: The rise in the loss of a trained model when its weights are quantized after training for inference, measured against the loss that training left it with.
source: "[[kumar2024scaling]]"
locator: "Section 2, Notation; Section 5"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

**Post-train quantization degradation** is the change in the loss of a model that has finished pretraining when it is [[Post-training quantization|post-train quantized]] for inference. For a model of $p$ parameters trained on $n$ tokens at precision $P_{\mathrm{train}}$ and quantized after training to $P_{\mathrm{post}}$ bits, it is the loss of the quantized model less the loss of the model as training left it, written

$$\delta_{\mathrm{PTQ}}(p, n, P_{\mathrm{train}}, P_{\mathrm{post}}) = R_{\mathrm{PTQ}} - R_{\mathrm{train}},$$

where $R_{\mathrm{PTQ}}$ is the loss after quantization and $R_{\mathrm{train}}$ the loss at the end of pretraining. It is positive where quantization costs loss, and it is defined to be zero where the model is quantized to the precision it was trained in. It is a quantity of the trained model and of the quantizer, not of training: the weights are not updated after the loss $R_{\mathrm{train}}$ is measured.

```quote
The inference-time loss degradation induced by post-train quantization will be denoted $\delta_{\text{PTQ}}(N,D,P_{\text{train}},P_{\text{post}})$, and it is defined as the change in loss from performing post-training quantization compared to the end of pretraining.
```

> [!notation]
> - $\delta_{\mathrm{PTQ}}$ — the post-train quantization degradation: the loss after quantization less the loss at the end of pretraining.
> - $P_{\mathrm{train}}$ — the bit precision in which the model was trained.
> - $P_{\mathrm{post}}$ — the bit precision to which the trained model is quantized for inference.

## Remarks

- The source plots the validation loss on Dolma (Appendix J) and fits the degradation to the loss of the quantized model against the end-of-training loss of the same weights, quantized with GPTQ; it replicates the scaling of the degradation with AWQ and with round-to-nearest quantization (Section 3, Appendix F).
- The source quantizes the weights only, so the degradation it measures is that of weight-only post-train quantization, and the precision $P_{\mathrm{post}}$ is the precision of the weights.
- From Section 5 on the source treats $\delta_{\mathrm{PTQ}}$ as a function of the training precision as well and assumes that precision to be strictly greater than $P_{\mathrm{post}}$, defining the degradation to be zero when the two are equal (Section 5); this note defines the quantity itself and keeps that convention.
- The source writes the loss as `L` and the degradation as `\delta_{\text{PTQ}}`; this note writes the loss $R$, the wiki's symbol for the loss on new data.
