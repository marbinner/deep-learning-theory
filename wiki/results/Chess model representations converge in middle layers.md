---
type: result
summary: In seven chess models trained with different data, objectives and architectures, the middle-layer representations share more nearest neighbours with each other than with the raw board.
rigor: empirical
provenance: published
source: "[[litman2026all]]"
locator: "Section 5.2, Figure 4"
assumes: ["[[Chess]]", "[[Trained by human imitation, self-play or distillation]]"]
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, target, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

> [!notation]
> - $\rho$ — the mutual nearest-neighbour alignment score: the proportion of the $k$ nearest neighbours that two models share, averaged over positions.

Among seven public chess models — Maia 2400, DSC 150M, Leela T82 Early, Leela T82, Leela BT4, Leela CNN and DeepMind Searchless — the mutual nearest-neighbour alignment score $\rho$ in the middle layers is above the raw-board baseline in 20 of the 21 pairs, including pairs that set a convolutional network against a square-token transformer and against a transformer that reads the position as text. The models come from different training data, training objectives and architectures (though several share training data or lineage), yet their middle-layer representations group the same board positions near one another. The source reads this as evidence for the platonic representation hypothesis in a controlled domain.

```quote
The test is whether the models represent the same positions in their high-dimensional embedding space similarly, using a metric of shared neighbors from $k$ nearest neighbors. [...] Shared Neighborhoods ($\rho$): At their middle layers, all but one of the 21 model pairs share more nearest-neighbor positions than either model shares with the raw board, including pairs that set a convolutional network (Leela CNN) against square-token transformers and against a transformer that reads the position as text.
```

## Method

The alignment score $\rho$ is the proportion of the $k=10$ nearest neighbours that two models share, averaged over positions and then over three separate samples of $n=1000$ positions. For each position the residual stream after the middle layer is taken: for most models a $64 \times d_{\mathrm{model}}$ matrix flattened as one vector, for Leela CNN the output of its middle block read as 64 squares, and for Searchless its 77 position tokens. Values beyond the 0.95 quantiles are clipped and each vector is normalized. The raw board is scored as if it were a model, and its score against a model is the floor for that model.

## Remarks

The source uses mutual nearest neighbours rather than centered kernel alignment because CKA was dominated by raw-board signal at the middle layers. The absolute $\rho$ values are moderate (0.42 to 0.73), and one pairing, Leela T82 Early with Leela CNN, does not exceed the raw-board floor. The source says that "convergence" here means above-baseline similarity, not identity. Strength, training time and scale rise together, so the paper cannot cleanly attribute convergence to capability alone; the matched pair Leela T82 Early and Maia 2400 controls for strength but is a single pair. Only Leela provides public training checkpoints, so the trajectory results cover one family and one run per architecture, with no seed variation.
