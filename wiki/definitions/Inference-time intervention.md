---
type: definition
kind: procedure
axis: algorithm
summary: A steering procedure that ranks attention heads by how well a linear probe predicts a property and shifts the top heads along a chosen direction—in the paper, the difference of the mean truthful and false activations—by a strength.
source: "[[li2023inference]]"
locator: "Section 3"
assumes: ["[[Activation steering]]"]
review: draft
---

**Inference-time intervention** (ITI) chooses the steering vector from probes. It fits, for every attention head, a linear probe that predicts a property of the prompt and its continuation—here whether a question-answer pair is truthful—from the head's activation at the last token, and ranks the heads by the accuracy of the probe on held-out pairs. During inference it shifts the activation of each of the top $J$ heads along a direction chosen for that head, by a strength $\omega$ times the standard deviation of the head's activation along the direction:

$$z^{(l)}_h \leftarrow z^{(l)}_h + \omega\, s^{(l)}_h\, \rho^{(l)}_h .$$

For the heads that are not selected the shift is zero. The corrections are added to the attention output before it is written back to the residual stream, and the procedure is repeated for every generated token. The strength $\omega$ and the number of heads $J$ are chosen on held-out data.

```quote
If, during inference, we intervene to shift activations in the “truthful” direction, it seems possible that the network will provide more truthful answers to the benchmark questions. This is the basic strategy behind what we call inference-time intervention (ITI). [...] We first rank the truth-relatedness of all attention heads by their probe accuracy on the validation set. We take the top-$K$ heads as the targeted set. Then we estimate the standard deviation of activations along the truthful direction to be $\sigma_{l}^{h}$, using the activations from both the training and validation sets.
```

> [!notation]
> - $\omega$ — the strength of the intervention.
> - $J$ — the number of attention heads that are shifted.
> - $z^{(l)}_h$ — the activation of attention head $h$ in layer $l$, after attention and before it is written back.
> - $s^{(l)}_h$ — the standard deviation of that activation along the direction of the head's probe.
> - $\rho^{(l)}_h$ — the direction chosen for head $h$ in layer $l$, from its probe or from the difference of the means.

## Remarks

The source writes the head activation as `x_l^h`, the direction as `\theta_l^h` and the strength as `\alpha`; this note writes the layer above the symbol and the head below it, as the wiki does for layers. The source reports that the direction which connects the means of the truthful and the false activations, the *mass mean shift*, performed better than the normal of the probe's separating hyperplane, and uses it in its later experiments (Section 4.2 and Table 3).

The intervention is applied to the output of individual attention heads, not to the residual stream as a whole, and it is not applied to every head. The source selects the heads because only a subset of them are informative about truthfulness, and reports that intervening on all heads gave worse results (Section 5.5).

The source writes "truthfulness" in quotation marks and defines it by the TruthfulQA benchmark, the property that the probes predict. The same procedure applies to any property for which labelled pairs exist.
