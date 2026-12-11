---
type: result
summary: In LLaMA2-7B and 13B, setting the massive activations to zero destroys the model's performance, while setting them to their means changes nothing.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 3, Table 3"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Massive activation]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In LLaMA2-7B and LLaMA2-13B, setting the [[massive activation]]s to zero in the hidden state of the layer where they first appear, and leaving the rest of the computation unchanged, destroys the model's performance. In LLaMA2-7B the perplexity on WikiText, C4 and PG-19 becomes infinite, and in LLaMA2-13B it rises to 5,729, 5,526 and 4,759; the mean zero-shot accuracy over BoolQ, PIQA, WinoGrande, ARC-Easy and ARC-Challenge falls from 68.95% to 36.75% in LLaMA2-7B and from 71.94% to 37.50% in LLaMA2-13B. Setting the same activations to their empirical means, computed over 100 sequences from RedPajama, leaves the perplexities and accuracies nearly unchanged, which the paper reads as the activations being constants that do not depend on the input, that is, biases.

```quote
Intriguingly, there is a significant degradation in model performance, e.g., exploding perplexity numbers. [...] We find that there are negligible changes in perplexity and zero-shot accuracy. This shows that their values are constants and input agnostic, i.e., functioning similarly to bias terms.
```

## Method

The intervention is made once per model, on the hidden state of the layer where the massive activations first appear: layer 2 in LLaMA2-7B and layer 4 in LLaMA2-13B. The altered hidden state is fed to the next layer and the computation continues as usual. The perplexity is measured on WikiText, C4 and PG-19, and the zero-shot accuracy on BoolQ, PIQA, WinoGrande, ARC-Easy and ARC-Challenge. The means are computed on 100 sequences from RedPajama, and the intervention is repeated with an equal number of activations whose magnitudes are close to the median of the hidden state.

## Remarks

- Setting an equal number of activations of median magnitude to zero in the same way leads to no drop in performance, which the paper reports as a comparison (Section 3).
- The statement is about two models and one intervention point each. It does not say that the values carry no information at all, only that replacing each by its mean leaves the measured performance unchanged.
- The paper does not test inputs outside natural text, so the claim that the values are input-independent is supported on the text it used.
