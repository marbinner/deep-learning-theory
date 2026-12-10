---
type: result
summary: On indirect object identification in GPT-2 small, ACDC recovers the circuit with a higher area under the ROC curve than subnetwork probing and head pruning under the KL divergence, but not under the task-specific logit difference.
rigor: empirical
provenance: published
source: "[[conmy2023towards]]"
locator: "Section 4.1, Figure 3 and Appendix E, Table 2"
assumes: ["[[Indirect object identification task]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Circuits and mechanistic interpretability]]"]
review: draft
---

On the [[Indirect object identification task]] in GPT-2 small, the circuit that earlier work found by hand is treated as the ground truth, and an algorithm is scored by how well the edges it selects match it: the true-positive rate is the share of edges of the circuit that it keeps, and the false-positive rate is the share of edges outside the circuit that it keeps. Over the thresholds of each method, **Automatic Circuit DisCovery** (ACDC) has a higher area under the ROC curve on this task than subnetwork probing and head importance score for pruning, the two baselines the paper adapts to circuit discovery, when the methods optimize the KL divergence; the paper's table of areas under the ROC curve gives, for the edge-level curves on this task with corrupted activations, 0.869 for ACDC, 0.789 for HISP and 0.823 for SP. The result is not robust to the metric: when the methods optimize the task-specific logit difference instead, the same table gives 0.589 for ACDC, against 0.836 for HISP and 0.707 for SP, so ACDC is then below HISP, and the paper says ACDC "is not a very robust method".

The recovery is not complete. When ACDC optimizes for the logit difference, it does not recover the negative heads of the circuit, which write in the direction opposite to the answer; even when it optimizes for low KL divergence, they are recovered only at very small thresholds. The paper says that this is a limitation of every method that optimizes a single metric: components that are actively harmful to the behaviour are systematically missed.

```quote
Furthermore, ACDC achieves a greater AUC on the IOI and Greater-Than and tracr-reverse tasks than both of the other methods, and hence overall is the optimal algorithm. [...] A limitation with all existing methods is that they optimize a single metric. This means they systematically miss internal model components such as the “negative” components found in previous work (IOI, Docstring) that are actively harmful for performance. The IOI recovery runs were not able to recover negative heads when optimizing for logit difference.
```

## Method

ACDC takes a computational graph of the model at a chosen granularity, a dataset of prompts that elicit the behaviour, a corrupted version of each prompt, and a threshold. It visits the nodes from the output to the input, and for each edge into a node it removes the edge if the KL divergence between the whole model's predictions and those of the resulting subgraph rises by less than the threshold. An edge outside the subgraph is replaced by its activation on the corrupted input. The experiments use GPT-2 small and small transformers on five circuits from earlier work: IOI, Docstring, Greater-Than, and two tasks compiled with tracr. The ROC curve of a method is drawn over its threshold, its regularization parameter or the number of components it prunes, and the area under it is reported.

## Remarks

The ground truth is the circuit reported by earlier work, which the paper says is likely to contain extraneous edges and to miss important ones, so the comparison has no independent standard. ACDC is reported to be sensitive to the corrupted distribution and to fail at some settings: it does poorly on the two tracr tasks when corrupted activations are used, and recovers them when activations are patched with zeros. The paper evaluates circuits of GPT-2 small and small transformers, not of larger models.

The comparison of the areas under the ROC curve is metric-dependent. The main text reports that ACDC has a greater AUC than both baselines on IOI, Greater-Than and tracr-reverse, and the sweep of the main text optimizes the KL divergence for tasks where that makes sense; Appendix E re-runs the same experiments with the task-specific metric and with zero patching, and its tables report the areas under the curve for every combination. For IOI with corrupted activations and edge-level curves, the KL metric gives 0.869 for ACDC, 0.789 for HISP and 0.823 for SP, while the task-specific metric gives 0.589 for ACDC, 0.836 for HISP and 0.707 for SP; the paper says of the task-specific runs that ACDC "works better for Docstring, but worse for Greater-Than and IOI, indicating that it is not a very robust method".
