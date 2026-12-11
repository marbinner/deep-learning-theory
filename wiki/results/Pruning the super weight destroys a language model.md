---
type: result
summary: Pruning one scalar weight of the down projection of Llama-7B raises the perplexity on WikiText-2 from 5.67 to 1,211 and lowers zero-shot accuracy to guessing, while pruning the other 7,000 largest weights does not.
rigor: empirical
provenance: published
source: "[[yu2024super]]"
locator: "Section 3 and Table 1"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective, algorithm]
uses: ["[[Super weight]]"]
about: ["[[Massive activations]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In Llama-7B, setting the [[super weight]] to zero raises the perplexity on WikiText-2 from 5.67 to 1,211.11 and on C4 from 7.08 to 763.65, and lowers the average zero-shot accuracy over ARC-Challenge, ARC-Easy, HellaSwag, Lambada, PIQA, SciQ and WinoGrande from 70.11% to 35.14%, which the paper describes as the level of guessing. Pruning instead the other 7,000 largest-magnitude weights of the model, some of which are larger than the super weight, leaves the average accuracy at 69.22% and the perplexities at 7.57 and 6.08.

```quote
In Llama-7B, pruning the super weight, a single scalar, completely destroys the model’s ability to generate text; the average accuracy of zero-shot downstream tasks effectively plummets to zero. Conversely, pruning the other top 7,000 outliers, including outliers that are larger than the super weight, affects no more than a few percentage points.
```

## Method

The paper sets the super weight to zero and evaluates the model on seven zero-shot benchmarks with the language-model evaluation harness, and computes the perplexity on WikiText-2 and C4. The comparison is made against the same model with its other 7,000 largest-magnitude weights pruned. The super weights are identified from the input and output activations of `mlp.down_proj` in a single forward pass.

## Remarks

- The paper reports super weights, at most six in a model, in the Llama, Llama2, Mistral, OLMo and Phi-3-mini models of its Table 2, and reports that instruction fine-tuning leaves their coordinates unchanged.
- The statement is about pruning in a released checkpoint, not about the effect of a super weight during training.
- The paper reports that restoring the massive activation of the same channel after pruning the super weight recovers about 42% of the lost accuracy, so the super weight's effect is only partly through that activation (Section 3.2).
