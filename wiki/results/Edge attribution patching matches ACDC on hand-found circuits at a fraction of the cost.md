---
type: result
summary: On two hand-found circuits in GPT-2 small and one in a 4-layer attention-only transformer, edge attribution patching has the largest area under the ROC curve on two and competes with ACDC on the third, at a constant number of passes.
rigor: empirical
provenance: published
source: "[[syed2023attribution]]"
locator: "Section 4.1 and Figure 2"
assumes: ["[[Clean and corrupted prompt pairs]]", "[[Causal language modeling on natural text]]", "[[Edge attribution patching (procedure)]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
about: ["[[Automated circuit discovery]]"]
review: draft
---

On the indirect object identification and Greater-Than tasks in GPT-2 small and the Docstring task in a 4-layer attention-only transformer, the circuit that earlier work found by hand is the ground truth, and a method is scored by the area under the ROC curve of the edges it selects, over the range of its threshold. [[Edge attribution patching (procedure)|Edge attribution patching]] has the largest area under the curve on the IOI and Greater-Than tasks, while [[Automatic Circuit DisCovery (procedure)|ACDC]] used with the KL divergence metric is better on the Docstring task. The paper concludes that edge attribution patching outperforms the earlier methods because it is competitive with ACDC on recovering circuits while needing a constant number of forward and backward passes, whereas the number of forward passes that ACDC needs grows with the number of nodes.

```quote
The ROC curves in Figure 2 suggest the performance of EAP is better than ACDC overall: it has the maximal AUC in Figure 2a-2b, while ACDC used with the KL Divergence metric outperforms EAP in Figure 2c. ACDC outperformed the existing methods HISP and Subnetwork Probing methods [conmy2023automated]. We conclude EAP outperforms all previous methods for circuit discovery, since it is competitive with ACDC on recovering circuits while significantly reducing the computational demand: EAP only takes a constant number of forward and backwards passes while the number of forward passes required by ACDC is scaling exponentially with the number of nodes.
```

## Method

The tasks are the three that earlier work had solved with a hand-found circuit: indirect object identification and Greater-Than in GPT-2 small, with the logit difference and the probability difference as the metrics, and Docstring in a 4-layer attention-only transformer, with the logit difference. For each, the clean and corrupted prompts are those of the earlier work, and the edges of the hand-found circuit are the positive class of the classification. Every edge of the computational graph is scored by edge attribution patching, the scores are sorted by absolute value, and the top $k$ edges are kept, for the values of $k$ that draw the ROC curve. ACDC is run with the task metric and with the KL divergence, over a range of thresholds.

## Remarks

The ground truth is the circuit that earlier work found by hand, which the paper says is likely to contain extraneous edges and to miss important ones. The approximation that edge attribution patching makes is weak: on the Docstring task the coefficient of determination of its scores against those of activation patching is 0.27, and the line of best fit has gradient 0.531, so it overestimates the effect by about a factor of two. The paper reports that running ACDC on the subgraph that edge attribution patching keeps improves the true-positive and false-positive rates on the Docstring task. The experiments are on two tasks of GPT-2 small and one task of a 4-layer attention-only transformer, and the statement does not say how the two methods compare on a task with no hand-found circuit.