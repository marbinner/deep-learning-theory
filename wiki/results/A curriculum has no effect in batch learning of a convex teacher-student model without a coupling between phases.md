---
type: result
summary: In batch learning of a convex teacher-student model, the final minimum is fixed by the last data slice alone, so the order of the earlier slices changes nothing unless the loss couples the phases.
rigor: heuristic
provenance: published
source: "[[saglietti2022analytical]]"
locator: "Section 4"
assumes: ["[[One-layer teacher-student model]]", "[[Sparse teacher]]", "[[Difficulty-dependent irrelevant input variance]]", "[[Exact minimizer of the training objective]]", "[[Logistic loss]]", "[[L2 regularization (definition)]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
about: ["[[Curriculum learning]]"]
models: ["[[Teacher-student setup]]"]
review: draft
---

Consider batch learning in a [[One-layer teacher-student model|one-layer teacher-student model]] with a [[Sparse teacher|sparse teacher]] and [[Difficulty-dependent irrelevant input variance|difficulty-dependent irrelevant input variance]], in the [[Proportional asymptotics|high-dimensional limit]]. Each phase minimizes the [[Logistic loss|logistic loss]] with an [[L2 regularization (definition)|L2 penalty]] exactly on its data slice, so the fitted parameters are an [[Exact minimizer of the training objective|exact minimizer]] of that phase's objective. Without a modification of the loss that couples successive phases, the final minimum is the minimizer of the last slice alone, and the order in which the earlier slices were presented has no effect on the final predictor.

```quote
Without further modification, curriculum can have no effect in this setting: due to the convex nature of the teacher-student setup [22], the network is bound to converge to a minimum uniquely determined by the final slice of data, with no memory of the progress made at intermediate steps.
```

## Derivation

The source argues from convexity in Section 4: a convex objective on the last slice has a unique minimizer, and exact minimization of that slice erases the parameters reached in earlier phases. The paper then adds an elastic coupling, a Gaussian prior centred on the previous phase's solution, and analyzes the resulting coupled system with the replica method.

## Remarks

- The result is about the minimum that exact optimization reaches, not about the path taken to it. It does not say that a curriculum cannot change the trajectory of a finite optimization run, only that the final minimum of the convex problem is fixed by the last slice.
- The paper's remedy is a modification of the loss: an elastic coupling between phases, whose strength is a hyperparameter (Section 4). This statement is about the case without that coupling.
