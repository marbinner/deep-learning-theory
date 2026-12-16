---
type: assumption
summary: The sequence model is one Mamba block, without the gating branch of the block, so the selective state space layer acts on the tokens on its own.
axis: architecture
models: ["[[Associative recall task]]"]
source: "[[huang2025input]]"
locator: "Theorem 2"
about: ["[[Memory for selective recall]]"]
review: draft
---

The sequence model is a single [[Mamba]] block: one short convolution over the tokens and one [[Selective state space model|selective state space layer]], with no gating branch multiplied onto the output of the layer, and nothing else — no attention, no feed-forward block, no second layer. The block is the one the source's constructions write down, and its state is the state of the selective layer alone.

```quote
There exists a $1$-layer Mamba model without gating that solves MQAR with $\kappa$ pairs using embedding size $d=O(\kappa+\log|V|)$, and state size $N=\kappa$.
```

## Remarks

- The condition is about the number of layers and about what is in a block; it says nothing of the gate inside the layer. The selective state space layer of Mamba has its own nonnegative gate, and this condition allows it: the source itself distinguishes the two, reading the constructions of Theorems 2 and 3 as working "thanks to the input selectivity of S6", the input-dependent step and projections of the layer, while "without gating" names the gate branch of the block, the elementwise product of the layer output with a projection of the tokens, which the condition rules out and which the source's experiments disable to verify the constructions. The gate branch is a separate mechanism: the source's Theorem 4 keeps it and uses it to retrieve the pair, where the SSM layer has no input selectivity.
- The source's Mamba-2 construction (Theorem 3) is under the same condition, and differs in what the convolutions in front of the layer compute. Its Mamba with an S4D mixer (Theorem 4) has one layer and a short convolution too, but that construction retrieves the pair with the gating branch of the block, so it is not under the condition of this note.
- This is a stronger condition than the [[Non-gated state space model]] of [[merrill2024illusion]], which forbids the gate, the increment, the output and the skip map of the layer from depending on the position, and is what [[Diagonal state space model]] does not.