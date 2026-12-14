---
type: definition
kind: quantity
summary: The amount of in-domain data that a from-scratch model of the same size would have needed to reach the loss that a pretrained and fine-tuned model reaches.
source: "[[hernandez2021scaling]]"
locator: "Section 1.2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **effective data transferred** $D_{\mathrm{T}}$ is the amount of additional Python code, in characters, that a model of the same size trained from scratch on Python would have needed to reach the same loss on held-out Python as a model pretrained on natural language, or on an equal mix of natural language and non-Python code, and fine-tuned on Python. It is the part of the total effective data that is credited to pretraining rather than to the fine-tuning data. The **total effective data** is

$$D_{\mathrm{tot}} = D_{\mathrm{F}} + D_{\mathrm{T}},$$

where $D_{\mathrm{F}}$ is the size of the fine-tuning set, in characters. The definition holds everything else fixed: the two models have the same size and are compared at the same loss.

> [!notation]
> - $D_{\mathrm{T}}$ — the effective data transferred: the amount of Python, in characters, that a from-scratch model of the same size would have needed to reach the fine-tuned model's loss.
> - $D_{\mathrm{F}}$ — the size of the fine-tuning set, in characters.
> - $D_{\mathrm{tot}}$ — the total effective data: the fine-tuning set plus the effective data transferred, in characters.

```quote
$D_{E}$ - total effective data, the amount of python, in characters, that a model trained on python from-scratch of the same size would have needed to achieve the same loss on python as a pre-trained model. [...] $D_{T}$ - effective data transferred, the amount of additional python, in characters, that a model trained on python from-scratch of the same size would have needed to achieve the same loss on python as a pre-trained model.
```

## Remarks

- The paper writes the quantity as `D_T` and measures data in characters; this note keeps the paper's symbol because the wiki's $n$ counts examples, and the two sizes here are counted in characters.
- The comparison is at a fixed loss and a fixed model size, so the effective data is the amount of Python a from-scratch model of the same size would have needed to reach the loss the fine-tuned model reaches (Figure 1).
- The paper says that its estimation of the effective data goes through interpolation, and that this interpolation is poorly conditioned in the high-data regime (Appendix D).
