---
type: assumption
summary: The loss that training reduces is the average over tokens of the log-likelihood loss of next-token prediction on the corpus of text.
axis: objective
source: "[[olsson2022induction]]"
locator: "Argument 1, per-token losses"
review: draft
---

The loss that training reduces is the average over tokens of the log-likelihood loss of next-token prediction on the corpus of text. The paper never names the loss; the one statement it makes of what the loss is comes in the description of the per-token losses it measures. The training setup is stated in the Model Analysis Table and the Model Details section rather than in one passage, so there is no single passage giving the objective.

```quote
The model's loss is an average of billions of log-likelihood losses for individual tokens.
```

## Remarks

- The source calls the loss a log-likelihood loss averaged over tokens and does not name it; identifying it with the [[cross-entropy loss]] of the next-token prediction is this note's identification, not the paper's wording.
- The source says nothing about a separate regularizer term, in either direction; the only schedule it reports for these runs is the weight decay of the small models, which was reduced at about 4750 steps (roughly 5 billion tokens), beyond the range in which the phase change occurs, and the learning-rate warm-up, which ramps up over the first 1.5 billion tokens.
- The [[in-context learning score]] is a difference of two of these per-token losses, at position 500 and at position 50.
