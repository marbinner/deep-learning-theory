---
type: assumption
summary: "A model in the suite is trained by one of three objectives: human imitation, self-play, or distillation from a stronger engine."
axis: objective
source: "[[litman2026all]]"
locator: "Section 2.3, Table 1"
review: draft
---

The model is trained by one of three objectives the suite uses: **human imitation**, which supervises the model on the moves humans played; **self-play**, on which the model is trained on games it or an earlier run of itself played, with the search's move distribution and the game's result as targets; or **distillation**, on which a student model is trained to mimic the win probability of each move of a stronger teacher engine. The three are studied as a single condition of the suite, so a statement that names this condition is about the pool of models trained by any of the three, not about one of them.

```quote
Reinforcement learning (RL) and self-play with search targets and game outcomes were used to train Leela CNN, which learned from its own self-play games. [...] Imitation from human games supervised the training of the Maia models and DSC 150M. [...] Supervised Distillation trains a "student" model to mimic a stronger "teacher" so that it can play well without search. [...] The Searchless model we use was distilled from Stockfish, the strongest chess engine.
```

## Remarks

- The wiki has no single note for self-play as an objective: [[Supervised imitation of an expert]] and [[Knowledge distillation (definition)]] name two of the three, and the self-play objective is named here together with them rather than as a separate condition.
- The condition does not say which optimizer implements the update, nor how long training runs; those are conditions on the algorithm and on the regime.
- Several models share training data or lineage (T82 and BT4 use the same self-play games), so the condition names the objective, not the independence of the data (Section 6).