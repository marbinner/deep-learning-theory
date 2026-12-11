---
type: definition
kind: quantity
summary: The number of times the workers of a distributed run exchange their models with each other or with a server.
aliases: [Communication round]
review: draft
---

A **communication round** is one exchange of models, or of model updates, between the workers of a distributed training run and the place where they are combined, usually a server. The number of communication rounds of a run is the number of such exchanges, counted once for the whole run and not once per worker, so a run that synchronizes every $h$ steps for $T$ steps has about $T/h$ rounds, where $h$ is the gap between synchronizations.

> [!notation]
> - $h$ — the gap between two synchronizations: the number of steps a worker takes between two rounds.
> - $T$ — the number of steps of the run, counted per worker.

## Remarks

- One round may carry a model, a gradient, or a difference of either; what is counted is the exchange, not its size. A run whose rounds carry more parameters per round is therefore not distinguished here, although its cost is larger.
- The quantity is the one that communication-limited training tries to reduce. The number of gradient steps per worker is a separate quantity, and a method that reduces one at the cost of the other is compared by both.
