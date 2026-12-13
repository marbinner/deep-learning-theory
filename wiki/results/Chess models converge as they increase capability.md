---
type: result
summary: Two chess models with different architectures and training data grow increasingly aligned with each other as they train, while moving away from their untrained controls.
rigor: empirical
provenance: published
source: "[[litman2026all]]"
locator: "Section 5.5, Figure 8; Appendix Figures A1 (T82 checkpoints, untrained Leela CNN control) and A2 (Leela CNN checkpoints, untrained T82 control)"
assumes: ["[[Chess]]", "[[Trained by human imitation, self-play or distillation]]"]
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, target, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

> [!notation]
> - $\rho$ — the mutual nearest-neighbour alignment score: the proportion of the $k$ nearest neighbours that two models share, averaged over positions.

Over training, the two networks grow more aligned with each other. Over T82's training its mutual nearest-neighbour alignment score $\rho$ with the final Leela CNN rises from 0.42 to 0.53, and over Leela CNN's training its $\rho$ with the final T82 rises from 0.27 to 0.53. Neither moves toward the other's untrained network: over the same training, $\rho$ with an untrained Leela CNN falls from 0.37 to 0.27, and $\rho$ with an untrained T82 from 0.20 to 0.12. The two training runs converge on each other, which rules out the alternative that training makes a network grow toward any generic network that reads a chess board.

```quote
As it trains, Leela T82 grows more like a convolutional Leela model trained on entirely different data, and vice versa. Over T82's training its $\rho$ with the final Leela CNN rises from 0.42 to 0.53, and over Leela CNN's training its $\rho$ with the final T82 rises from 0.27 to 0.53. [...] So the two training runs converge on each other (Figure 8). This rules out the alternative that training makes a network grow toward any generic network that reads a chess board.
```

## Method

The similarity score $\rho$ is measured between nine T82 checkpoints (steps 29,000 to 7,464,000) and the final Leela CNN network, with an untrained Leela CNN (the first checkpoint of its run) as a control, and then the reverse with seventeen Leela CNN checkpoints against the final T82, with an untrained T82 (its architecture with freshly drawn random weights) as a control. Four networks from abandoned earlier starts of T82's run are included since nothing before step 29,000 is published. The T82 direction is drawn in Appendix Figure A1 and the Leela CNN direction in Appendix Figure A2; both are summarised in Figure 8.

## Remarks

Only Leela provides public training checkpoints, so the trajectory results cover one family and one run per architecture, with no seed variation. Strength, training time and scale rise together, so the paper cannot cleanly attribute convergence to capability alone. The source also notes that as T82 grows stronger, its alignment with Maia 2400 falls from 0.64 to 0.48, and it suggests that human-imitation models remain anchored to human perceptual biases that a self-play network leaves behind as it grows stronger.
