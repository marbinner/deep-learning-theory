---
type: definition
kind: object
summary: A single scalar weight in the down projection of an early MLP layer whose removal destroys a language model, although it is not the largest of the outlier weights.
source: "[[yu2024super]]"
locator: "Section 3"
review: draft
---

A **super weight** is a single scalar entry of the down-projection weight matrix of an early MLP layer of a language model, whose removal, by setting it to zero, destroys the model's ability to generate text, while pruning the other 7,000 largest-magnitude weights of the model can be done with little effect. The paper finds at most six of them in each of the models it examines, all in `mlp.down_proj`.

```quote
Our investigation reveals a surprising fact about even this group of weight outliers: There exists a single, scalar weight that, despite not being the largest, holds more importance than thousands of other outlier weights combined. We call this single scalar weight a super weight.
```

## Remarks

- The definition is by the effect of removing the weight, not by its magnitude: the paper reports that a super weight is not the largest of the outlier weights (Section 3).
- The paper identifies a super weight from the spikes in the input and output activations of the down projection in one forward pass, and gives the coordinates of the super weights of the Llama, Llama2, Mistral, OLMo and Phi-3-mini models in its Table 2.
- The name is the paper's; the wiki keeps it because the statements on this page use it for the same object.
