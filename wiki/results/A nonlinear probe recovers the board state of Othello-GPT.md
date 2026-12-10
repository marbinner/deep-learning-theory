---
type: result
summary: A two-layer MLP probe on the residual stream of Othello-GPT recovers the colour of each tile with an error rate as low as 1.7%, while a linear probe on the same activations has an error rate of about 20%.
rigor: empirical
provenance: published
source: "[[li2023emergent]]"
locator: "Sections 3.1 and 3.2, Tables 1 and 2"
assumes: ["[[Othello move-prediction task]]", "[[Championship Othello games]]", "[[Cross-entropy loss]]"]
unreported: [initialization, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Emergent world representations]]"]
review: draft
---

Othello-GPT is an 8-layer transformer trained on the [[Othello move-prediction task]]. A probe that reads the residual stream after layer $l$ recovers the state of each of the 64 tiles of the board, classified as Black, White or Empty, as follows.

- **Nonlinear probe.** A two-layer MLP probe on the residual stream, whose output is a softmax over the three colours, reaches an error rate of $1.7\%$ at layer 7 on the synthetic dataset, and between $9.4\%$ and $12.8\%$ on the championship dataset; on a randomly initialized network the same probe reaches $25.4\%$ to $26.4\%$.
- **Linear probe.** A probe that is one linear map followed by a softmax has an error rate that never goes below $20.4\%$ on the synthetic dataset, and at every layer the probe on the trained network is only a few points better than on a randomly initialized network, for example $20.4\%$ against $27.6\%$ at layer 3.

The paper reads the gap as evidence that the board state is represented nonlinearly in the trained network's activations.

```quote
The probe accuracy for trained networks, shown in Table 2, is significantly better than the linear probe in absolute terms. By contrast, the baseline (probing a randomized network with nonlinear probes) shows almost no improvement over the linear case. These results indicate that the probe may be recovering a nontrivial representation of board state in the network’s activations. In section 4, we describe intervention experiments validating this hypothesis.
```

## Method

A probe is fitted to pairs of a residual-stream activation and the board state that follows the game prefix the activation was computed on, with the pairs split $8{:}2$ into training and validation; the error rates are on the validation set. The linear probe has one weight matrix and the nonlinear probe two, with a ReLU between them; the hidden width is the probe's hyperparameter. A probe is trained for each of the 8 layers separately, on both the synthetic and the championship datasets, and on a randomly initialized network as a baseline. A constant guess of Empty errs on $47\%$ of the tiles.

## Remarks

The source writes the class probabilities as `p_θ(x_t^l)` and the layer as `l`; here $l$ is the wiki's index of a layer. The source's error rates are the fraction of tiles at which the probe's most likely class is not the true one.

The probe is fitted to the representation that it reads, so a low error rate shows that the board state is decodable from the activations, and not that the model computes with it. The paper turns to interventions for the second question (see [[Editing the probed board state changes the moves Othello-GPT predicts]]).

The follow-up work of [[nanda2023emergent]] changes the target of the probe from the absolute colours to the colours relative to the player, and then a linear probe succeeds. That paper says that its results do not contradict this one and add to the understanding of emergent world models (Section 1).
