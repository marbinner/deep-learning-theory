---
type: result
summary: Gradient-descent edits to the residual stream of Othello-GPT that make a probe report a different board state move the model's predicted moves towards those legal in that state.
rigor: empirical
provenance: published
source: "[[li2023emergent]]"
locator: "Section 4.2, Figure 3"
assumes: ["[[Othello move-prediction task]]", "[[Cross-entropy loss]]"]
unreported: [initialization, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Emergent world representations]]"]
review: draft
---

Let a partial game be given to Othello-GPT, and let the board state that the probe reports be the one it reads from the residual stream. Modify the residual stream at the last position, from layer 4 to the last layer, by gradient descent on the probe's cross-entropy score for a single tile $s$, so that the probe reports the board state that agrees with the original everywhere except at $s$. Then the model's next-move predictions move towards the moves legal in that edited state: on 1,000 test cases whose edited state is reachable by legal play the average number of errors is $0.12$, and on 1,000 cases whose edited state is unreachable it is $0.06$. Without the intervention the same measure is $2.68$ and $2.59$.

```quote
For both benchmarks, $L_{s}=4$ (intervening $5$ layers) gives the best result: average errors of $\bm{0.12}$ and $\bm{0.06}$ respectively. Compared to baseline errors ($\bm{2.68}$ and $\bm{2.59}$), the proposed intervention technique is effective even under unnatural board states, suggesting the emergent representations are causal to model predictions.
```

> [!notation]
> - $s$ — the tile whose state the intervention changes.

## Method

The intervention optimises the activation vector itself, not the probe's weights: at each layer from $L_s$ to the last, the activation is moved a step against the gradient of the probe's cross-entropy loss for the target state of the tile, and the later layers are recomputed from the edited activations. The error of a case is the number of false positives plus false negatives when the predicted moves that the model ranks highest are compared with the set of moves legal in the edited state, as many predictions as there are legal moves there. The null baseline is the model's prediction before the intervention, scored against the legal moves of the edited state. The paper reports $L_s = 4$ as the best starting layer, which intervenes on 5 layers.

## Remarks

The unnatural subset is the stringent part of the test: those board states cannot be reached by legal play and so are far from the training distribution, and a model that merely reproduced its training sequences would not predict moves that are legal only in such a state.

The measured quantity is the number of errors in the predicted set of legal moves, not the probability that the model assigns to each move, and it is averaged over the 1,000 cases of each subset. The paper does not report how the edited activations compare with the activations the model would have computed from a game that reaches $B'$; it reports the change in predicted moves.
