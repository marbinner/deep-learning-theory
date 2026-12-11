---
type: result
summary: On factual recall in GPT-2 XL under Gaussian noising and probability, patching a window of adjacent MLP layers at once gives a peak effect 1.40 to 1.75 times that of summing single-layer effects, and single-layer patching gives a weak peak.
rigor: empirical
provenance: published
source: "[[zhang2024best]]"
locator: "Section 5, Sliding window patching"
assumes: ["[[Factual recall task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
quantity: ["[[Indirect effect of a mediator]]"]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[factual recall task|factual recall]] prompts in GPT-2 XL, patching the MLP activations at the last subject token one layer at a time gives only a weak peak at the middle layers. Patching a window of adjacent layers at once, which is the method of [[meng2022locating]], gives a more pronounced localization: under Gaussian noising with probability as the metric, the ratio of the peak effect of the window to the peak of the sum of the single-layer effects is 1.40, 1.75 and 1.59 for windows of 3, 5 and 10 layers. Over the combinations of window size, metric and corruption method, the window typically gives at least 20% more peak effect than the sum.

```quote
Sliding window patching offers $1.40$×, $1.75$× and $1.59$× peak value than summation of single-layer patchings. Single-layer patching (a) suggests a weak peak. [...] For each window size, we compute the ratio of the maximum patching effect at the middle MLP layers between sliding window patching and summation of single-layer patching. Over the combinations of window sizes, metrics and corruption methods, we find sliding window patching typically provides at least $20\%$ more peak effect than the summation method.
```

## Method

The experiment patches the MLP activations at the last subject token of the factual prompts of [[meng2022locating]] in GPT-2 XL. In the first condition it restores one MLP layer at a time and sums the effects of adjacent layers to give an aggregate for each layer; in the second it restores a window of adjacent layers at once. The window sizes are 3, 5 and 10, and the effects are measured by probability and by logit difference under Gaussian noising and under symmetric token replacement. The three ratios of Figure 5 are those under Gaussian noising with probability as the metric; the finding over all combinations is reported separately.

## Remarks

The paper offers two explanations for the difference and calls them speculation: a window may suppress the flow of corrupted information between the patched layers, which single-layer patching does not, and a window of layers may jointly compute something that no single layer computes. It says that the result of sliding-window patching is the joint effect of the whole window and not of one layer, and recommends patching single layers first and using a window only when the single-layer effects are small.
