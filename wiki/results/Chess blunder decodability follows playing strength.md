---
type: result
summary: Across eight chess models, the decodability of blunders from a model's activations follows playing strength, not training regime.
rigor: empirical
provenance: published
source: "[[litman2026all]]"
locator: "Section 5.1, Figures 2 and 3"
assumes: ["[[Chess]]", "[[Trained by human imitation, self-play or distillation]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, target, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

> [!notation]
> - $C$ — the inverse regularization strength of the logistic regression probe, a hyperparameter of the blunder probe.

The maximum AUC of a linear blunder probe depends almost entirely on playing strength (rank correlation +1.00 over eight models, three of which are one Maia network conditioned on different Elo inputs and are not independent), not on whether the model was trained by imitation, self-play or distillation. The decodability of blunders from a model's activations follows playing strength, not training regime. Leela T82 Early and Maia 2400 share nearly identical playing strength (0.28 vs. 0.30 points lost per move) and show very similar blunder-recognition trajectories across model depth.

```quote
We fit blunder probes and measured AUC against readout point for every model. We expected to find different maximum AUC values or growth trajectories between outcome trained and imitation trained networks. Surprisingly, we found that this prediction does not hold up. In fact, the maximum AUC value per model depended almost entirely on strength (Figures 2 and 3).
```

## Method

The blunder probes are small linear classifiers that read a layer's activations and try to differentiate a blunder from a good move. The probe takes in the residual at the move's from-square and to-square and uses logistic regression on balanced classes and an L2 penalty with $C=0.001$. The test is scored by Receiver Operating Characteristic (ROC) area under curve (AUC). Searchless runs one sequence per move, so for it the probe takes the residual at that move's token instead. The probes were fit on 2,000 positions from blitz games, and the dataset may not generalize to other time controls or skill levels.

## Remarks

Blunder probes show that information is linearly available, not that the model uses it. Probes receive from- and to-square residuals, so inputs carry some move information themselves, and models with different tokenizations (notably Searchless) start from different baselines. The ranking of blunder-probe AUC against strength (rank correlation +1.00) uses only eight models, three of which are one Maia network conditioned on different Elo inputs and are not independent.
