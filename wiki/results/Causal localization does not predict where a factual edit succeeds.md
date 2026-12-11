---
type: result
summary: On 652 CounterFact facts in GPT-J, the causal-tracing effect at a layer is slightly negatively correlated with ROME's rewrite score there, and the choice of edit layer explains 94.7% of the variance against 0.1% for tracing.
rigor: empirical
provenance: published
source: "[[hase2023does]]"
locator: "Sections 4.2, 4.3 and 5.3, Table 3"
assumes: ["[[CounterFact]]", "[[Causal tracing]]", "[[Rank-one model editing]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
excludes: ["[[Localization-informed editing]]"]
review: draft
---

On 652 facts from CounterFact that GPT-J completes correctly, the rewrite score of [[rank-one model editing]] at a layer is slightly negatively correlated with the [[causal tracing]] effect at that layer: the correlation is minus 0.13 with a p-value below 0.001, and it is near zero in most layers. A linear regression of the rewrite score on the edit layer alone explains 94.7% of its variance; adding the tracing effect raises this to 94.8%, so tracing explains 0.1% of the variance once the edit layer is known.

Across five editing problems (the base error injection and the four variants: tracing reversal, fact erasure, fact amplification and fact forcing) and four editing methods (ROME, MEMIT and constrained fine-tuning at one and at five layers), tracing effects add at most 3.2% of explained variance over the edit layer, whose R-squared averages 58.5%. In the one variant that matches causal tracing's noisy input and target, fact forcing, tracing adds about 3% for the finetuning methods and under 1% for ROME and MEMIT, and the edit layer remains the better predictor.

```quote
We see that the choice of layer explains almost all of the variance in rewrite score (94.7%), while adding the tracing effect to the model raises the $R^{2}$ only to 94.8%. This means that the tracing effect is able to explain only 0.1% of the variance in edit success when accounting for the choice of edit layer.
```

## Method

The authors repeat causal tracing on GPT-J with a tracing window of five layers and measure ROME's rewrite score at layers 1, 5, 6, 9, 13, 17, 21, 25 and 28, with layer 6 as ROME's default. The rewrite score is the improvement in the probability of the false target as a fraction of the maximum possible improvement, and the tracing effect is the fraction of the clean probability restored by copying a representation into the noised run. The regression uses the edit layer as a categorical variable and the tracing effect as a continuous one.

## Remarks

The result does not say that factual recall is not localized; the paper says that causal tracing reveals where information is carried in the forward pass, which it calls a different question from where to intervene to change what the model expresses. The experiments use GPT-J (6B) and GPT-2 XL, CounterFact and zsRE, and layer-level localization and MLP editing methods; the paper says the conclusions may not extend to larger models, other forms of knowledge or other methods.
