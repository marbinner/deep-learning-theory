---
type: result
summary: In an Othello-playing transformer, a linear probe recovers the board state relative to the player with near-perfect accuracy, and adding its directions to the residual stream changes the predicted moves.
rigor: empirical
provenance: published
source: "[[nanda2023emergent]]"
locator: "Sections 3.2 and 4.3"
assumes: ["[[Othello move-prediction task]]"]
unreported: [initialization, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Linear representation hypothesis]]"]
review: draft
---

In OthelloGPT, an 8-layer transformer with 8 attention heads and a 512-dimensional residual stream, trained on the [[Othello move-prediction task]], a linear probe on the residual stream recovers the board state at each layer when each tile is encoded as Mine, Yours or Empty relative to the player whose turn it is: its accuracy is $90.9\%$ at the input, $99.0\%$ at layer 4 and above $99\%$ from layer 5. A probe for the absolute colours Black, White and Empty reaches at most $75.0\%$ at any layer, against $98.7\%$ for a non-linear probe.

Adding the probe directions to the residual stream at every layer changes the model's predicted moves to those legal in the edited board state, with an average of $0.10$ errors when the colour of a tile is flipped and $0.02$ when a tile is erased, against $2.723$ and $2.73$ with no intervention.

```quote
Our linear probes achieve high accuracy by layer 4. Unbeknownst previously, we show that the emerged board state is linearly encoded. [...] Our interventions are equally effective as that of gradient-based editing, and confirms that our interpretation of each linear direction matches how the model uses such directions.
```

## Method

The probes are trained per layer on the residual stream of 3,500,000 game sequences, with a held-out set of 1,000 games; each probe maps the residual stream to a three-way classification of every tile. The intervention adds the probe direction of a tile, scaled by a constant, to the residual stream at every layer, on 1,000 test cases, and counts the moves that the model then predicts that are not legal in the edited board state.

## Remarks

The source writes the hidden dimension as `D` and the layer as `l`; the numbers here are its Table 1 and Table 2.

The 8-layer transformer is called OthelloGPT in the source, and was trained by the earlier work that the paper builds on; the source uses its weights, says that it was trained to predict the next valid move, and does not report its initialization or its optimizer. The probe is fitted to the representation that it reads, so the accuracy is evidence that the board state is linearly decodable; the interventions are the evidence that the model uses these directions, which the source reports as the reason for them.

The model does not play Othello well and is not trained to: the training moves are chosen uniformly, so the task is to track the board and predict any legal move, not to choose a good one.
