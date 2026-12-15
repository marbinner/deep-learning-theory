---
type: assumption
summary: "Train twice on the same input sample and initialization, drawing fresh independent label flips for the second run."
axis: regime
assumes: ["[[A rotated triple with independent label flips]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

For [[A rotated triple with independent label flips]], fix the task and condition on the training inputs. Draw two label vectors $y^{(1)},y^{(2)}$ independently given these inputs. Train a predictor with each, sharing any other training randomness, fixed independently of both label draws. Measure predictions on the full population of inputs at the same fixed update count.

A separate intervention may replace all training labels at a specified update by the conditional means on the same inputs, keeping the entire history up to that point. This uses the hidden task. It is available to an evaluator and is excluded from a rule predicting which model to train.

## Remarks

Varying only the flips isolates sensitivity to the label draw. It leaves the effects of input sampling and initialization in the common part of the comparison.
