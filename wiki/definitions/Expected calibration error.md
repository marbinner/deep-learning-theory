---
type: definition
kind: quantity
aliases: [Expected calibration error (ECE), Calibration error]
summary: The bin-size-weighted gap between the confidence a classifier reports and the frequency with which its most confident prediction is right; the formula is the standard one and the source names the quantity without stating it.
source: "[[daxberger2021laplace]]"
locator: "Section 4.2 and Figure 6, where the quantity is named and measured"
review: draft
---

Let a classifier predict, on an input $x$, a distribution over the $C$ classes, and let its **confidence** be the largest of the predicted probabilities, $\max_j \mathbb{P}(y = j \mid x)$. Split the test inputs into bins by confidence, and let the **expected calibration error** be the bin-size-weighted average, over the bins, of the gap between the mean confidence in a bin and the fraction of the inputs of that bin whose predicted class is the true one,

$$\mathrm{ECE} = \sum_{i} \frac{|B_i|}{n} \left| \operatorname{acc}_i - \operatorname{conf}_i \right| ,$$

with $B_i$ the inputs of bin $i$, $\operatorname{acc}_i$ the accuracy in the bin and $\operatorname{conf}_i$ the mean confidence in the bin. It is zero when every bin is perfectly calibrated and grows as the reported confidence and the observed accuracy come apart.
```quote
In (a), we report accuracy and, to measure calibration, negative log-likelihood (NLL) and expected calibration error (ECE)—all evaluated on the standard test sets. In (b) and (c), we plot shift intensities against NLL and ECE, respectively.
```

> [!notation]
> - $\mathrm{ECE}$ — the expected calibration error of a classifier on a set of inputs.
> - $C$ — the number of classes.
> - $\operatorname{acc}_i$ — the fraction of the inputs of bin $i$ whose predicted class is the true one.
> - $\operatorname{conf}_i$ — the mean confidence of the classifier on the inputs of bin $i$.

## Remarks

- A classifier that always answers with probability one is uncalibrated whenever it is wrong; the measure is of the agreement of the reported probabilities with the observed frequencies and not of the accuracy.
- [[daxberger2021laplace]] report it beside the negative log likelihood, which measures both the accuracy and the sharpness of the probabilities, and note that a variant can be better out of distribution at the cost of slightly worse in-distribution calibration.
- The source reports this quantity by name and does not restate its formula, and the source it names is the only source in the wiki for it: the formula above and the binning of it are the standard ones, and no paper of this wiki states them. The source's own experiment names no number of bins, so the choice of it is this note's.