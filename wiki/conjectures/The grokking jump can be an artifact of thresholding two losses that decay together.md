---
type: conjecture
summary: The late jump of the test accuracy can come from the accuracy measure, when it counts errors below a threshold and the test loss decays together with the training loss but behind it.
status: open
provenance: published
source: "[[levi2023grokking]]"
locator: "Abstract; Sections 1, 3.1.4 and 5"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher-student setup (definition)]]", "[[Squared loss]]"]
models: ["[[Teacher-student setup]]", "[[Linear regression]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

The late and sharp rise of the test accuracy in [[Grokking]] can be an artifact of the accuracy measure. It then marks no transition from memorization to understanding. The gradients come from the training loss, so the test loss falls with it but more slowly. An accuracy that counts the points with an error below a threshold rises quickly once the loss comes near the threshold. The delay is the time between the moments at which the training loss and the test loss pass the same level. The network does not change qualitatively at the jump.

The authors claim this for a linear student of a linear teacher with Gaussian inputs, trained on the squared loss. They present it as a possible origin of grokking, not as the only one.

```quote
We demonstrate that the sharp increase in generalization accuracy may not imply a transition from "memorization" to "understanding", but can simply be an artifact of the accuracy measure. [...] Grokking in this setting does not imply any “interesting” generalization behavior, but rather the simple fact that the generalization loss decays slower than the training loss, because the gradients are set by the latter.
```

## Remarks

- The word "can" is part of the claim. In the authors' model the accuracy is an explicit function of the loss, and they call this "a useful peculiarity of this model" that does not hold in more general settings (Section 3.1.4). For deeper and nonlinear networks they report preliminary results only (Section 4).
- This explanation concerns what is measured. It names no mechanism inside the network, so it does not compete with the others for the same runs. It puts one question to each run: is there a delay in the test loss, or only in an accuracy?
- What would speak against it in a given run: a test loss that stays on a plateau or rises while the training loss falls, or features that change at the time of the jump. [[gromov2023grokking]] and [[nanda2023progress]] report test losses of that kind on modular arithmetic, so the explanation does not cover their runs.
- [[kumar2023grokking]] says the same of accuracies that are defined by a threshold: "grokking in accuracy does not imply grokking in loss" (Section 16.3). That paper does not take all grokking to be of this kind, and proposes [[Grokking arises when a network first fits in the lazy regime and leaves it late]].
- A different threshold moves both jumps. In the authors' model the delay between them tends to a value that does not depend on the threshold, but only as the threshold goes to zero (Equations 12 and 26). At any larger threshold the delay depends on it. Figure 1 (right) draws one curve for each threshold.
- In the same model the test loss goes to zero only if there are fewer input dimensions than samples. Otherwise it levels off, and the student does not generalize perfectly (Section 3.1.1).
- [[Error-function fits give grokking sharpness decreasing with relative gap]] does not test this explanation, because it varies no threshold. Its authors say only that a common S shape of accuracy curves "might suggest a thresholding mechanism" of this kind.
- [[Emergence as a metric artifact]] makes the same kind of argument about jumps with the scale of a model instead of the time of training.
