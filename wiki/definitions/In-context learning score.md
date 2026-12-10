---
type: definition
kind: quantity
summary: "The in-context learning score of a trained model is the average loss of its 500th token minus the loss of its 50th token, averaged over dataset examples."
source: "[[olsson2022induction]]"
locator: "Key Concepts, in-context learning score; Argument 1, first observation; Model Analysis Table, In-context learning score"
review: draft
---

The **in-context learning score** of a trained model is the loss that it assigns to the 500th token of a context, minus the loss it assigns to the 50th token, averaged over the examples of the dataset:

$$\mathrm{score} = \mathrm{loss}_{500} - \mathbb{E}\left[\mathrm{loss}_{50}\right],$$

where $\mathrm{loss}_k$ is the [[cross-entropy loss|cross-entropy loss]] of the token at position $k$ of the context. The score is positive when the model predicts a late token better than an early one, which is what it means for the model to use its context, and the paper measures it as roughly 0.4 nats after the phase change.

> [!notation]
> - $\mathrm{score}$ — the in-context learning score, defined above.
> - $\mathrm{loss}_k$ — the cross-entropy loss of the token at position $k$ of the context.

```quote
In-context learning score: the loss of the 500th token in the context minus the average loss of the 50th token in the context, averaged over dataset examples. [...] We chose the 500th and 50th token indices somewhat arbitrarily. The 500th token is near the end of a length-512 context, and the 50th token is far enough into the context that some basic properties of the text have been established [...] We will also show that picking different numbers here does not change our conclusions. [...] Our first observation is that if we measure in-context learning for transformer models over the course of training (defined as the 50th token loss minus the 500th token loss as described in Key Concepts), it develops abruptly in a narrow window early in training (roughly 2.5 to 5 billion tokens) and then is constant for the rest of training. [...] In-context learning score: We compute what we call the "in-context learning score" as the average loss of the 500th token minus the average loss of the 50th token (for a length-512 context) over training.
```

## Remarks

- The paper writes the two terms in the opposite order in Argument 1, where the 50th-minus-500th phrasing appears, and in the Key Concepts definition and the Model Analysis Table, where the 500th-minus-50th phrasing appears; the formula above is the order the 0.4 nats are measured in, which is the one this note takes, and the locator names all three places.
- The 500th token is near the end of a length-512 context and the 50th far enough into the context that basic properties of the text are established; the authors chose the two indices arbitrarily and show that other choices do not change their conclusions.
- The score is a heuristic measure of how much a model improves its predictions from early to late in the context. It does not isolate specific behaviours of interest; the other conception of in-context learning in the literature, represented in Brown et al., measures performance on specific prompted tasks rather than the loss at increasing token indices.
- The source writes the score as a difference of two losses; the formula above is this note's restatement.
