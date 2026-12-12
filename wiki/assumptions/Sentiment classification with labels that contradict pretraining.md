---
type: assumption
summary: Three-way sentiment classification of financial news sentences, with the labels in the demonstrations rotated to conflict with pretraining or replaced by abstract labels.
axis: [data, target]
source: "[[agarwal2024manyshot]]"
locator: "Section 4.1"
review: draft
---

The task is three-way sentiment classification of financial news sentences. The paper replaces the labels shown in the demonstrations in two ways: the default labels are rotated, so that [negative, neutral, positive] becomes [neutral, positive, negative], which conflicts with sentiment learned in pretraining; or they are replaced by the abstract labels [A, B, C], which removes any sentiment association. The demonstrations are sampled from the validation set with the replaced labels, and the evaluation input is a sentence whose true sentiment is to be predicted. The condition names the data and the target together because the replacement changes the meaning of the labels that the prompt pairs with the inputs.

```quote
Here, we revisit their study using many-shot ICL on the Financial PhraseBank (FP) sentiment analysis dataset [40]. Like Kossen et al. [30], we study label relationships that affect pre-training biases: Flipped Labels: Default labels are rotated, that is, [‘negative’, ‘neutral’, ‘positive’] becomes [‘neutral’, ‘positive’, ‘negative’]. This conflicts with sentiment biases an LLM might have learned. Abstract Labels: We use [‘A’, ‘B’, ‘C’], removing any pre-existing sentiment association [63].
```

## Remarks

- The condition fixes the data and the labels of the prompt, not the number of shots or the model; a statement that assumes it names those in its own text.
- The evaluation labels stay the true sentiment labels: what is replaced is the labels shown in the demonstrations, so the model must read the mapping from the prompt rather than rely on its pretraining.
- The paper revisits an earlier study of few-shot in-context learning with conflicting labels; that study is not a condition of this setup and is not cited here.
