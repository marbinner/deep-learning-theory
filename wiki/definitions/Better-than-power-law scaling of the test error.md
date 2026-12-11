---
type: definition
kind: property
summary: The test error falls faster than the power law of training on the full data, as exponential decay does.
source: "[[sorscher2022beyond]]"
locator: "Abstract"
uses: ["[[Data pruning algorithm]]"]
review: draft
---

The test error $R$ falls **faster than a power law** in the number of retained examples $n_{\mathrm{prune}}$ when, over the range measured, it decreases faster than the power law $c\, n_{\mathrm{prune}}^{-\alpha}$ that training on the full data follows, where $\alpha$ is the exponent fitted to that curve. The case that [[sorscher2022beyond]] names is exponential decay, $R \asymp \mathrm{e}^{-c n_{\mathrm{prune}}}$, which on logarithmic axes is a curve that bends downward rather than a straight line.

> [!notation]
> - $c$ — a positive constant.
> - $\alpha$ — an exponent of the power law that the test error beats.

```quote
Here we focus on the scaling of error with dataset size and show how in theory we can break beyond power law scaling and potentially even reduce it to exponential scaling instead if we have access to a high-quality data pruning metric that ranks the order in which training examples should be discarded to achieve any pruned dataset size.
```

## Remarks

- The property is comparative: a curve beats a power law only against a stated baseline. On this page the baseline is the power law fitted to the curve of training on the full data.
- The frontier of the perceptron theory falls at least exponentially, so for it the property holds with every exponent. The ResNet experiments compare their curves with the single power law fitted to the unpruned curve.
- Over a finite range any falling curve resembles some power law, so the property is a statement about the trend over the range that was measured and not about a limit.
