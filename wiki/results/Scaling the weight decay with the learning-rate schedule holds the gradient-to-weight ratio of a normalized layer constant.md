---
type: result
summary: Scaling the weight decay of the normalized layers by the learning rate over its maximum holds the gradient-to-weight ratio at a constant value along the schedule and removes the end-of-training rise of the gradient norm.
rigor: heuristic
provenance: published
source: "[[defazio2025]]"
locator: "Section 5"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]"]
about: ["[[Weight decay]]"]
review: draft
---

Let a normalized layer satisfy [[Output invariant to a scaling of the weights]] and be trained with the [[Weight decay (definition)|weight decay]] of strength $\lambda$, at a learning rate $\eta_t$ that follows any schedule with maximum $\eta_{\max}$. Replace the decay by the schedule-corrected decay

$$\hat\lambda_t = \lambda\,\frac{\eta_t}{\eta_{\max}},$$

applied to the normalized layers only. Then the steady state of the gradient-to-weight ratio of the layer,

$$\frac{\lVert g_t\rVert}{\lVert v_t\rVert} = \sqrt{\frac{2\hat\lambda_t}{\eta_t}} = \sqrt{\frac{2\lambda}{\eta_{\max}}},$$

is the constant value it would have at the maximum learning rate, and no longer moves with the schedule. The correction decouples the steady-state target from the schedule: with the uncorrected decay the target is $\sqrt{2\lambda/\eta_t}$ and rises as the schedule drives $\eta_t$ to zero, which the source identifies as the mechanism of the end-of-training rise of the gradient norm; with the correction the target is fixed. The source applies the correction to SGD and to Adam, calling the corrected methods SGDC and AdamC, and reports on a 200B-token run of a 120M-parameter Llama-3-architecture language model on FineWeb-Edu that AdamC reaches notably lower loss and largely removes the increase of the gradient norm in the second half of training, and on ImageNet training of a ResNet-50 model that SGDC eliminates the rapid end-of-training increase of the gradient norm while a slow upward trend remains.

```quote
We propose a correction to apply to the weight decay term to completely decouple the steady-state target from the the learning rate schedule. This correction is simply:

$$\hat{\lambda}_{t}=\lambda\frac{\gamma_{t}}{\gamma_{\text{max}}},$$

where $\gamma_{\max}$ is the maximum learning rate during the schedule, and $\hat{\lambda}$ is the corrected weight decay parameter. Using this value results in a steady state of:

$$\frac{\left\|g_{t}\right\|}{\left\|x_{t}\right\|}=\sqrt{\frac{2\hat{\lambda}_{t}}{\eta}}=\sqrt{\frac{2\lambda\frac{\gamma_{t}}{\gamma_{\text{max}}}}{\gamma_{t}}}=\sqrt{\frac{2\lambda}{\gamma_{\text{max}}}}.$$
```

> [!notation]
> - $\hat\lambda_t$ — the corrected weight decay at step $t$: the decay strength scaled by the learning rate over its maximum.
> - $\eta_{\max}$ — the maximum learning rate of the schedule; the source writes the learning rate `γ` and this wiki writes it $\eta$ ([[Notation for training]]).
> - $v_t$ — the weight vector of the normalized layer, as in [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]].
> - $g_t$ — the gradient of the loss with respect to the weight vector at step $t$, as in [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]].

## Derivation

In the source, Section 5, by substitution into the steady state of Section 3: the steady state of the gradient-to-weight ratio under coupled decay is $\sqrt{2\lambda/\eta_t}$, so replacing $\lambda$ by $\lambda\eta_t/\eta_{\max}$ cancels the $\eta_t$ and leaves $\sqrt{2\lambda/\eta_{\max}}$, constant in $t$. The source notes that uncoupled decay alone does not fix the behaviour: with the step $v_{t+1} = v_t - \eta_t g_t - \lambda_t v_t$ the steady state is $\sqrt{2\lambda_t}/\eta_t$, which still depends on the schedule.

## Remarks

- The correction rests on the same steady-state argument as [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]], which assumes a steady state in a noisy, non-stationary system; the source supports the correction by experiment, on the two problems of Section 6, and reports that on ImageNet a slow upward trend of the gradient norm remains after it.
- The source applies the correction to the normalized layers only, and for the transformer of its language-model experiment, where the normalization is no longer a linear-followed-by-norm structure, it treats every linear layer but the output layer as normalized (Section 6). Whether the correction helps the unnormalized layers is not tested.
- The factor $\eta_{\max}$ keeps the scale of the decay consistent with the uncorrected case at the maximum learning rate; it is a convention of the source, and the statement of the steady state does not depend on it.
- The loss improvement the source reports for AdamC on the language model is a measured effect on one model and one corpus; the statement above claims only the constancy of the steady-state target, which is algebra, and the removal of the end-of-training rise, which is measured.