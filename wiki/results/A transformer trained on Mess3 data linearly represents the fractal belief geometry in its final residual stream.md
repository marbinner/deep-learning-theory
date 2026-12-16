---
type: result
summary: "A four-layer transformer trained on data from the Mess3 process has a 2D subspace of its final residual stream, fitted by linear regression, whose geometry matches the fractal belief-state geometry of the process."
rigor: empirical
provenance: published
source: "[[shai2024belief]]"
locator: "Section 3.1"
assumes: ["[[Training data from a known edge-emitting hidden Markov process]]", "[[A residual-stream regression recovers the belief state]]", "[[Predicting the next token of a hidden Markov sequence]]", "[[Next-token prediction (definition)]]", "[[Stochastic gradient descent (definition)]]"]
shows: ["[[Belief-state representation]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: "[[Belief-state geometry]]"
review: draft
---

Under the condition that the training data come from the [[Mess3 process]], a [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] with three hidden states over the tokens $\{\texttt{A}, \texttt{B}, \texttt{C}\}$, a four-layer single-head transformer trained on next-token prediction of its sequences by [[Stochastic gradient descent (definition)|stochastic gradient descent]] at learning rate $0.01$ for $1{,}000{,}000$ epochs in batches of $64$ sequences with no weight decay has a linear representation of the [[Mixed-state presentation]]'s geometry in its final residual stream: a 2D subspace of the $64$-dimensional residual activations of the final layer, before the layer norm and unembedding, found by the affine regression of [[A residual-stream regression recovers the belief state]], matches the fractal geometry of the $2$-simplex of the ground-truth [[Belief state|belief states]]. The match is a fit of the geometry of the activations to the ground-truth simplex, not a next-token prediction: the regression's label is the exact belief state computed from the process's token-labeled transition matrices.

```quote
The Mess3 MSP has a fractal structure, shown in Figure 5B, providing a highly non-trivial test of our theory’s prediction. [...] Using linear regression, we identified a 2D subspace of the 64-dimensional residual activations that best matched the ground-truth belief distributions from the MSP. Remarkably, the geometry of this 2D subspace closely resembled the predicted fractal structure (Figure 5C)
```

## Method

The source trains a four-layer, single-head, $64$-dimensional transformer on sequences from the Mess3 process by [[Stochastic gradient descent (definition)|stochastic gradient descent]] at learning rate $0.01$ for $1{,}000{,}000$ epochs in batches of $64$ sequences with no weight decay, and records the final-layer residual activations of every input sequence at every context position; it fits the affine regression of [[A residual-stream regression recovers the belief state]] and inspects the geometry of its image. The controls of Section 3.1 (Figure 6) are: the simplex structure emerges gradually over training rather than coming with the architecture; a regression trained on $20\%$ of the input-activation pairs still reproduces the geometry on the held-out $80\%$ with similar mean squared error; and a regression whose input-point correspondences are shuffled collapses its output to the centre of the simplex, so the fractal appearance is not an artifact of projecting high-dimensional data onto a chosen shape ([[shai2024belief]], Section 3.1, Figure 6).

## Remarks

- The source reports that the result holds for the activations after the final layer norm as well ([[shai2024belief]], Section 3.1, footnote 3, Figure S1).
- The regression tests the presence of the belief state in the activations, not that the model computes the belief update; the source says so in Section 4.4.
- The pairwise structure of next-token predictions is preserved in the belief state representation for Mess3 ([[shai2024belief]], Section 3.2, Figure 7D): the degeneracy case is [[A transformer trained on RRXOR data represents its belief geometry only across the layers, not in any one]].