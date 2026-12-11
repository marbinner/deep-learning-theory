---
type: result
summary: In late Othello games the linear probe puts the correct board state in a later layer than the layer whose projection already predicts the legal moves, so the board state is not always computed before the move.
rigor: empirical
provenance: published
source: "[[nanda2023emergent]]"
locator: "Section 5.4, Figure 5"
assumes: ["[[Othello move-prediction task]]"]
unreported: [initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Emergent world representations]]"]
review: draft
---

In OthelloGPT, let the **board layer** of a position be the earliest layer at which the linear probe recovers all 64 tiles, and its **move layer** the earliest layer at which projecting the residual stream through the unembedding gives all the legal next moves among the predictions it ranks highest. In the opening and middle game the board layer comes first, as a model that computes the board and then the moves would have it, except in the first few timesteps, where the paper reports that the board and the moves are sometimes computed in the same layer. From about move 30 the order reverses for a growing fraction of positions: the moves are correct at an earlier layer than the board state. The paper calls this behaviour MoveFirst and reports that intervening on the board state still changes the moves predicted in these end games.

```quote
To our surprise, we find that in end games, the model often computes legal moves before the board state (black bars). We henceforth refer to this behavior as MoveFirst, and share some thoughts.
```

## Method

The board layer is found by applying the linear probe of [[The board state of OthelloGPT is linearly encoded relative to the player]] to the residual stream at each layer and taking the earliest layer at which every tile is classified correctly. The move layer is found by applying the unembedding to the residual stream at each layer and taking the earliest layer at which the predictions it ranks highest are all legal, as many of them as there are legal moves at that position. For each position the paper records which of the two comes first, and plots the proportion against the move number.

## Remarks

The finding limits the reading of the board representation as the circuit that produces the prediction. The paper's explanation is that in the end game there are few empty tiles and every empty tile is likely to be legal, so simpler features may suffice to predict the moves; it reports that the board representation is still used there, since an intervention on it lowers the number of errors to $0.112$ from a baseline of $1.988$ (Section 5.4). It also reports that the accuracy of the board probe itself falls near the end of the game, and says that it cannot tell whether the model does not compute the full board state because another circuit suffices, or learns another circuit because the board state is hard to compute there.

This is a statement about where in the layers the two readings succeed, not about the order of computation in time: the layers are applied in sequence, and the finding is that the reading of the moves succeeds before the reading of the board.
