---
type: assumption
axis: [data, target]
summary: "The data are paired inputs from two different modalities, one example from each modality per pair, and the task relates the two members of a pair."
source: "[[liang2022mind]]"
locator: "Section 1, Figure 1(a)"
review: draft
---

The data consist of paired inputs from two different modalities (for example an image and its caption): each example pairs one input from each modality, and the task relates the two members of the pair so that a paired input from one modality is associated with the other. The source's paired inputs are image-caption pairs and, in the broader set of models, pairs drawn from the modalities the models relate.

```quote
Paired inputs from two modalities (e.g., image-caption) are sampled from the dataset and embedded into the hypersphere using two different encoders.
```

## Remarks

- The condition fixes the inputs and the pairing together, because the two inputs of a pair come from different modalities and the pairing is the target the model is trained to predict.
- The source writes that paired inputs are sampled from the dataset; it does not require the two modalities to be images and text for the phenomenon itself.
