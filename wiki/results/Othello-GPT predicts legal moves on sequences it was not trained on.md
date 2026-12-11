---
type: result
summary: Othello-GPT, trained only to predict legal Othello moves, predicts legal moves on game sequences that it was not trained on, so memorizing transcripts does not explain its accuracy.
rigor: empirical
provenance: published
source: "[[li2023emergent]]"
locator: "Section 2.3"
assumes: ["[[Othello move-prediction task]]", "[[Championship Othello games]]", "[[Cross-entropy loss]]"]
unreported: [initialization, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Emergent world representations]]"]
review: draft
---

On the [[Othello move-prediction task]], an 8-layer transformer with 8 attention heads and a 512-dimensional residual stream, trained by gradient descent on the [[cross-entropy loss]] between the predicted and the true next move, predicts a legal move as its top-1 output in all but $0.01\%$ of the positions of held-out synthetic games and all but $5.17\%$ of the positions of held-out championship games; an untrained model errs on $93.29\%$.

The paper rules out memorization of the training transcripts as the explanation: it removes a quarter of the game tree by deleting one of the four opening moves, trains on the remaining games, and reports an error rate of $0.02\%$ on sequences none of which the model has seen.

```quote
For our skewed dataset, we truncate one of these nodes (C5), which is equivalent to removing a quarter of the whole game tree. Othello-GPT trained on the skewed dataset still yields an error rate of $0.02\%$. Since Othello-GPT has seen none of these test sequences before, pure sequence memorization cannot explain its performance
```

## Method

The model is trained on 20 million synthetic games sampled uniformly from the leaves of the game tree, and on 7,605 plus 132,921 championship games from two online servers, split $8{:}2$ into training and validation. The error rate is the fraction of positions at which the top-1 predicted move is not legal. The skewed dataset is 20 million synthetic games with the opening move C5 removed.

## Remarks

The source's figure is a top-1 error rate, so a model that puts its highest probability on an illegal move fails the test even if it gives the legal moves high probability. The paper notes that different move sequences can reach the same board state, so the skewed dataset removes sequences rather than board states (footnote 4); it says that its aim is to prevent memorization of the input data, which is the move sequence.

The paper calls the model Othello-GPT and reports the datasets, the architecture, the loss and that training is by gradient descent. It does not report the distribution of the initial weights or the batch size.
