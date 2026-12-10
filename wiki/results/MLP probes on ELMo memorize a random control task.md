---
type: result
summary: With default hyperparameters, an MLP probe on the first layer of ELMo reaches 92.8 accuracy on a control task whose labels are random by word type, against 97.3 on part-of-speech tagging, a selectivity of 4.5.
rigor: empirical
provenance: published
source: "[[hewitt2019designing]]"
locator: "Section 1 and Table 1"
assumes: ["[[Control task]]", "[[Adam]]"]
quantity: ["[[Probe selectivity]]"]
architectures: ["[[Recurrent networks]]"]
about: ["[[Probing]]"]
unreported: [initialization]
review: draft
---

On the first contextual layer of ELMo, with the Penn Treebank, an MLP probe with one hidden layer of 1000 units and no dropout reaches $97.3$ accuracy on English part-of-speech tagging and $92.8$ on the [[Control task|control task]] for it, a [[Probe selectivity|selectivity]] of $4.5$. A linear probe on the same representations reaches $97.2$ and $71.2$, a selectivity of $26.0$. The control task can be solved only by memorizing the map from word type to tag, so the linguistic accuracy of the MLP probe on its own does not show that the representation, rather than the probe, carries the part-of-speech information.

```quote
We define control tasks corresponding to English part-of-speech tagging and dependency edge prediction, and use ELMo representations to conduct a broad study of probe families, hyperparameters, and regularization methods, evaluating both linguistic task accuracy and selectivity. [...] With popular hyperparameter settings, MLP probes achieve very low selectivity, suggesting caution in interpreting how their results reflect properties of representations. For example, on part-of-speech tagging, $97.3$ accuracy is achieved, compared to $92.8$ control task accuracy, resulting in $4.5$ selectivity.
```

## Method

The probes are trained on the Penn Treebank with its standard parsing splits, on the first contextual layer of the 5.5 billion-word pretrained ELMo, which the paper writes `ELMo1`. The linear probe is a multiclass softmax model of the representation; the MLP probe has one hidden layer with a ReLU and 1000 hidden units, and neither has dropout. Both are trained with Adam, with the learning rate halved after an epoch without a new minimum on the development set and training stopped when four such epochs occur in a row. Accuracy is reported on the development set. The control task assigns each of the 45 part-of-speech tags at random to each word type, from the empirical token distribution of the tags, so its marginal label distribution matches the linguistic task.

## Remarks

The paper's point is comparative rather than absolute: the two probes reach nearly the same linguistic accuracy, and the difference between them is in how much of that accuracy the control task can also produce. The same comparison on dependency edge prediction gives a bilinear probe $6.6$ selectivity, an MLP probe with one hidden layer $-0.7$ and one with two layers $1.9$ (Table 1).

The finding is about the first contextual layer of ELMo, a bidirectional LSTM, on English part-of-speech tagging. The paper reports that a hidden layer of 10 units, or a smaller training sample, or weight decay, can raise the selectivity of the MLP probes, but that dropout does not consistently do so.