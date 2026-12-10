---
type: result
summary: On eleven pretrained language models and fourteen classification datasets, the logit lens is more accurate at an early layer than at the final one when the few-shot demonstration labels are wrong.
rigor: empirical
provenance: published
source: "[[halawi2023overthinking]]"
locator: "Section 4, Figures 4 and 10"
assumes: ["[[Permuted-label few-shot classification]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
shows: ["[[Overthinking]]"]
about: ["[[Logit lens and tuned lens]]"]
review: draft
---

The source prompts pretrained language models with few-shot classification demonstrations whose labels are a cyclic permutation of the true classes, reads the model's prediction for the query from each intermediate layer with the [[Logit lens|logit lens]], and measures the calibrated classification accuracy of each layer's prediction. Under correct demonstrations the accuracy rises with depth. Under [[Permuted-label few-shot classification|permuted]] or random labels it follows the same trend at the early layers and then falls after a critical layer, and the two curves diverge at the same layers across almost all datasets of one model: for GPT-J, between layers 13 and 14 on all but two of the datasets. Reading the answer at layer 16 therefore beats the full model on all but one of the fourteen datasets, and decoding from an early layer beats the full model for the other ten models as well.

```quote
Accurate and incorrect demonstrations sharply diverge at “critical layers”. Given correct demonstrations, the accuracy tends to increase with layer depth. With permuted or random labels, the accuracy follows a similar trend at early layers, but then diverges and decreases at the later layers. [...] Moreover, for each model, the accuracies for correct and incorrect prompts diverge at the same layers across almost all datasets: we call these the critical layers. [...] Given incorrect demonstrations, we observe “overthinking”: decoding from earlier layers performs better than decoding from the final layer. For example, for GPT-J, using $p_{16}$ (the first $16$ layers) achieves a better accuracy than the full model on all but one dataset (Figures 3, 4b).
```

## Method

Each prompt is a task instruction, $k$ demonstrations from a classification dataset and a query input, with $k$ from 0 to 40. For each of fourteen text-classification datasets and eleven pretrained models — GPT-J-6B, GPT2-XL-1.5B, GPT-NeoX-20B, four Pythia models, Llama2-7B and three instruction-tuned models — the source samples 1000 prompts per setting and measures the calibrated accuracy of the prediction read from each layer: for a two-class task, how often the correct label has a higher probability than its median probability over the dataset, which the source says improves performance and reduces variability across prompts on the balanced datasets it uses. The critical layer is measured as the layer at which the accuracy gap between correct and incorrect demonstrations first reaches half of its final value.

## Remarks

- The result is an observation on released checkpoints, prompted without fine-tuning; the source does not report how the models were initialized, and its statement about their training is that overthinking is not a result of undertraining.
- The layer at which the early answer is read is reported as layer 16 for GPT-J and layer 19 for Llama2-7B, and the paper states no rule for choosing it, so the size of the gain is not an estimate that would transfer to a new model without measuring it first.
- Overthinking is not removed by scale or instruction tuning in the models the paper tests, and it appears for random and half-correct labels too, which the source reports as evidence that it is not an artefact of the permutation.
- The source traces the effect to late attention heads that attend to and copy the false labels of earlier demonstrations, and finds that ablating five such heads closes 38.9% of the accuracy gap on average.
