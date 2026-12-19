---
type: definition
kind: quantity
summary: The share of the gap between the model's loss and a randomized baseline's loss that a scrubbed model recovers; the metric the causal scrubbing posts use to score a hypothesis.
source: "[[Chan et al. 2022]]"
locator: "Appendix post, Section 2.1"
review: draft
---

The **percentage of loss recovered** of a [[Causal scrubbing hypothesis]] $h$ on a dataset $D$ is

$$\% \mathrm{loss\ recovered} = \frac{E_{\mathrm{scrubbed}} - E_{\mathrm{randomized}}}{E_{\mathrm{model}} - E_{\mathrm{randomized}}} \cdot 100\%,$$

where $E_{\mathrm{model}}$ is the loss of the unscrubbed model, $E_{\mathrm{scrubbed}}$ is the [[Scrubbed expectation]], and $E_{\mathrm{randomized}}$ is the randomized loss: the loss when the connection between the correct labels and the model's output is shuffled. The randomized loss is higher than the loss of a calibrated guess with no information, and it is used as the baseline because the trivial hypothesis that the model's inputs and outputs are unrelated gives $E_{\mathrm{scrubbed}} = E_{\mathrm{randomized}}$. A hypothesis whose scrubbed model keeps the model's loss scores 100%; the percentage can exceed 100% or be negative, and the post reads it "rather an arithmetic aid for comparing the magnitude of expected losses under various distributions" than a fraction.

```quote
As a baseline we use $E_\text{randomized}$, the 'randomized loss', defined as the loss when we shuffle the connection between the correct labels and the model's output. [...] Thus we define:

$\text{% loss recovered}(E_\text{model}, E_\text{scrubbed}) = \frac{E_\text{scrubbed} - E_\text{randomized}} {E_\text{model} - E_\text{randomized}} \cdot 100\%.$

This percentage can exceed 100% or be negative. It is not very meaningful as a fraction, and is rather an arithmetic aid for comparing the magnitude of expected losses under various distributions.
```

> [!notation]
> - $E_{\mathrm{model}}$ — the loss of the model itself, with no activation replaced.
> - $E_{\mathrm{scrubbed}}$ — the [[Scrubbed expectation]]: the loss under the replacements the hypothesis permits.
> - $E_{\mathrm{randomized}}$ — the randomized loss: the loss when the labels are shuffled against the model's outputs.

## Remarks

- The paren balance results post writes the same metric with the experiment's own losses: "(% loss recovered is defined to be 1 - (experiment loss - 0a loss) / 0b loss. This normalizes the loss to be between 0% and 100%, where higher numbers are better.)", where 0a is the unscrubbed model and 0b the randomized baseline. Because the losses there are cross-entropies, a larger loss is worse, and the fraction is written the other way round; the two formulas agree.
- The wiki's [[Faithfulness of a circuit]] of [[wang2023interpretability]] is not this metric: that one compares a circuit's task performance with the whole model's on clean inputs, measured by mean ablation, whereas this metric compares a hypothesis's scrubbed model with a randomized baseline, measured by resampling. The comparison is the wiki's, not the source's.
- Unlike [[Loss recovered]], which measures what a sparse autoencoder's reconstruction recovers of the gap between zero ablation and the original loss, this metric measures what a hypothesis's permitted replacements recover of the gap between the model and a shuffled-label baseline.