---
type: definition
kind: procedure
summary: Adapting a pretrained model to a downstream task by updating all of its parameters, starting from the pretrained weights.
axis: algorithm
source: "[[kumar2022fine]]"
locator: "Section 2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

**Fine-tuning** starts from a pretrained feature extractor $\Phi_0$ and an initial head $v_0$ of a [[Linear feature extractor with a linear head (definition)|linear feature extractor with a linear head]], and updates both the extractor and the head by gradient descent on the training objective. Every parameter of the model is trained; the pretrained extractor is only the starting point.

```quote
two popular methods to learn a predictor $f_{v,B}$ given training data from $P_{\mathsf{id}}$: [...] (ii) fine-tuning where both $v$ and $B$ are updated by performing gradient descent on some loss on the training data with $B$ initialized at $B_{0}$.
```

> [!notation]
> - $\Phi_0$ — the pretrained feature extractor.
> - $v_0$ — the head at initialization.

## Remarks

- The source states the procedure for squared-loss regression in an overparameterized linear model (Section 3.1). Fine-tuning also names the more general practice of updating all weights of a deep network, which the paper runs in its experiments (Section 4).
- The optimizer and the stopping time are no part of this definition. A statement that needs [[Gradient flow (definition)|gradient flow]] names it.