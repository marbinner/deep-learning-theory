---
type: open-problem
summary: "How much extra width or computation does a looped transformer need to simulate a transformer with different weights at each layer?"
home: "[[Open problems]]"
prerequisites: ["[[Looped transformers]]", "[[Expressivity of transformers]]"]
status: open
review: draft
---

> [!open]
> How much extra width, number of heads or computation does a looped transformer need to reproduce, on every input, a transformer of the same depth whose weights differ from layer to layer?

## The question

A [[Looped transformers|looped transformer]] applies one block of weights again and again, so the weights are the same in every loop, while an unshared transformer has a separate set of weights at each layer. The question asks what a looped transformer must pay to compute the same function as an unshared transformer of the same depth: whether it can do so with a constant enlargement of its width or number of heads, or with the same number of loops and attention operations, and how the cost depends on the depth and on how many layers of the target are actually distinct.

No paper cited on this page states the question as a precise conjecture, and the wiki holds no conjecture that states it. Several choices are left open by the question, and a precise version has to fix them: whether the simulation is identical on every input or only on one input or on a distribution; whether the arithmetic is exact over the reals or fixed precision; whether cost is counted in embedding width, feed-forward width, number of heads, number of loops, parameters or attention operations, which also grow with the input length; and whether one looped parameter set must simulate every unshared transformer, or each target may have its own looped weights. The constructions below are of the second kind: for each target model there is a looped model whose weights depend on the target. The question also has to say whether the target's order-of-magnitude depth is all distinct layers or at most a smaller number of distinct layer types repeated across the depth.

## What is known

The partial answers are constructions. They preserve the depth — a target is simulated with as many applications of a shared block as its depth — and pay for the sharing in width or in the number of heads. Two are for transformers and one is for feed-forward networks without attention.

![[A looped transformer simulates any unshared transformer of the same depth with wider states]]

Xie et al. simulate an unshared transformer with the same number of loops as its depth and the same number of heads, without biases, by widening the hidden state in proportion to the depth and padding the input accordingly. The simulation is identical on every input, in exact real arithmetic without LayerNorm. The paper's lower bounds are not about this class: they are for its [[Frozen-KV looped transformer|frozen-KV]] architecture and concern the number of loops on [[A frozen-KV looped transformer needs k loops for k-hop pointer chasing|k-hop pointer chasing]] and [[Set disjointness needs linearly many loops when the key-value cache is frozen|set disjointness]], not the width of a standard looped transformer.

![[A looped transformer simulates a non-looped transformer with R distinct layers]]

Saunshi et al. simulate a non-looped transformer of some number of layers, at most that many of them distinct, by looping a one-layer block once per target layer. The embedding size grows by the number of distinct layers plus two, the feed-forward hidden dimension is the target's multiplied by the number of distinct layers plus a term of order the depth, and the number of attention heads is multiplied by the number of distinct layers. When every layer of the target is distinct, all three counts grow linearly with the depth. The construction works under [[Constant-precision state]], bounded activation values and causal attention, and prepends a dummy token to the input. The source presents it as a simulation with fewer parameters and the same depth for a non-looped model whose layers repeat; for an unshared target the counts above are the theorem's.

![[A weight-tied input-injected network represents any deep network of the same depth]]

The earlier result of Bai et al. is not about attention. It represents any layer-stacked feed-forward network by a weight-tied, input-injected network of the same depth whose hidden layer is as wide as the sum of the original hidden layers, again a linear increase in width at fixed depth. The theorem is stated for feed-forward networks, not for attention.

## What a solution would have to show

An answer would be a pair of bounds for a stated class of unshared transformers and a stated looped architecture: a lower bound saying that some unshared transformers cannot be simulated by any looped transformer below a stated width, number of heads, number of loops or amount of attention computation, and a construction that meets the bound, perhaps trading more loops for less width or the reverse.

A solution would also have to name what it counts as computation, since widening a layer raises the cost of each of its attention operations as well as the parameter count, and would have to say whether a single looped parameter set simulates a whole family of unshared models or whether the looped weights may depend on the target. It would also have to say whether the target's depth is fully unshared or repeats layer types, because the counts of Saunshi et al. are stated in terms of the number of distinct layers (with $L$ loops and an $O(L)$ MLP term), while the width count of Xie et al. is stated in terms of the number of target layers. Finally, a separation would settle a case of the question: a family of functions that an unshared transformer computes and that no looped transformer of some stated width or number of heads computes in the same number of loops, or with the same attention computation.

## Approaches tried

- **Clock-routed widening** ([[xie2026expressivity]], Section 3.1 and Appendix E.1). Pad the hidden state into as many blocks as there are target layers plus one, add a one-hot clock that advances by one position each loop, and pack the distinct target layers into the blocks of a single shared layer; the clock bit supplies each layer's bias even though the shared bias is zero, and each loop writes the result into the next block and clears the previous one. It went as far as an identical simulation with the same number of loops and heads, zero biases and no dummy token, and stopped at that construction; it requires exact arithmetic without LayerNorm, and the lower bounds of the source are for the frozen-KV class rather than for this one.
- **Separate heads per layer with a dummy token** ([[saunshi2025]], Section 5.3 and Appendix B.2.1). Concatenate the distinct layer blocks in the feed-forward width and assign each distinct layer its own set of heads, add a depth counter and a layer-type indicator to the embedding, and prepend a dummy token whose value is zero so that heads of inactive layer types attend to it and return zero. It went as far as simulating any non-looped transformer with at most as many distinct layers as its depth, in as many loops as target layers, with the enlarged embedding, feed-forward width and number of heads stated in the result above, under constant precision, bounded activation values and causal attention. It stopped at that construction and gives no lower bound; for a target whose layers repeat, the source describes it as having fewer parameters and the same depth.
- **Block-shift for feed-forward networks** ([[bai2019deep]], Appendix C). Put the target layer matrices on the subdiagonal of one shared matrix, the first layer in a shared input matrix, and the biases stacked in one shared bias, so that the hidden state holds the outputs of all target layers after the same number of applications. It went as far as any layer-stacked feed-forward network with hidden width equal to the sum of the original widths, and stopped at feed-forward networks without attention; it proves no lower bound and states no theorem about transformers.
- **Explicit weights are not training.** All three approaches choose the looped transformer's weights from the target's. The theorems of Xie et al. characterize representational expressivity rather than optimization dynamics, and their analytical constructions are verified directly without gradient descent ([[xie2026expressivity]], Section 6 and Section 5.3).
