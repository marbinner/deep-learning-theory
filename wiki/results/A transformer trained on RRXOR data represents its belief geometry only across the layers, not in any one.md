---
type: result
summary: "A transformer trained on data from the RRXOR process represents its 36-state belief geometry across the concatenation of its layers' residual streams, not in any single layer."
rigor: empirical
provenance: published
source: "[[shai2024belief]]"
locator: "Sections 3.2 and 3.3"
assumes: ["[[Training data from a known edge-emitting hidden Markov process]]", "[[A residual-stream regression recovers the belief state]]", "[[Predicting the next token of a hidden Markov sequence]]", "[[Next-token prediction (definition)]]", "[[Stochastic gradient descent (definition)]]"]
shows: ["[[Belief-state representation]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: "[[Belief-state geometry]]"
review: draft
---

Under the condition that the training data come from the [[RRXOR process]], a [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] with five hidden states over the tokens $\{0, 1\}$ whose belief states include many that are degenerate in their next-token predictions, a four-layer single-head $64$-dimensional transformer trained on next-token prediction of its sequences by [[Stochastic gradient descent (definition)|stochastic gradient descent]] at learning rate $0.01$ for $1{,}000{,}000$ epochs in batches of $64$ sequences with no weight decay represents the geometry of its $36$-belief-state [[Mixed-state presentation]] in the concatenation of the residual streams of all its layers but not in the residual stream of any single layer. The representation is not a restatement of the next-token predictions: the correlation of the represented pairwise distances with the ground-truth belief distances is $R^2 = 0.95$, against $R^2 = 0.31$ with the distances of the next-token predictions, where on the Mess3 process the pairwise structure of next-token predictions is preserved in the belief state representation.

```quote
Interestingly, the RRXOR belief state geometry is not represented in any of the individual layers of the transformer, but is represented in the concatenation of the layers. This suggests that the belief state geometry is spread across multiple layers of the residual stream.
```

## Method

The source trains the same four-layer single-head $64$-dimensional transformer on sequences from the RRXOR process by [[Stochastic gradient descent (definition)|stochastic gradient descent]] at learning rate $0.01$ for $1{,}000{,}000$ epochs in batches of $64$ sequences with no weight decay, fits the regression of [[A residual-stream regression recovers the belief state]] on each layer and on the concatenation of the layers, and compares the mean squared errors (Figure 7E). It then compares the pairwise distances of the represented belief states with the pairwise distances of the ground-truth belief states and of the ground-truth next-token predictions (Figure 7D), reporting the $R^2$ of each correlation.

## Remarks

- The source reads the spread across the layers as supporting the hypothesis, motivated by Corollary 2 of Shalizi and Crutchfield (2001), that to perform as well as possible on next-token prediction, all the information about the past necessary to predict the entire future as well as possible must be present across the layers of each context window position's residual stream ([[shai2024belief]], Section 3.3 and 4.1).
- The source reports that a hand-built transformer solves RRXOR without the belief geometry linearly represented, and reads the linear representation found by training as a non-trivial empirical finding, not an architectural consequence ([[shai2024belief]], Section 4.1).
- On Mess3 the belief geometry persists to the final layer, which the source expects from the theory: in cases of belief states that are degenerate in their next-token predictions, distinctions can be lost before the unembedding, as in RRXOR ([[shai2024belief]], Section 3.3).