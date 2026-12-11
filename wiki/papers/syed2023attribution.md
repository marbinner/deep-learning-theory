---
type: paper
title: "Attribution Patching Outperforms Automated Circuit Discovery"
authors: [Aaquib Syed, Can Rager, Arthur Conmy]
year: 2023
venue: "NeurIPS 2023 ATTRIB Workshop"
arxiv: "2310.10348"
summary: Introduces edge attribution patching, a linear approximation to activation patching that scores every edge of a model's graph with two forward passes and one backward pass, and compares it with ACDC.
review: draft
---

## What it shows

- Defines **edge attribution patching** (EAP): the effect on a metric of replacing one edge's activation by its corrupted value is approximated by the first-order term of a Taylor expansion, the difference in activations times the gradient of the metric at the clean activation. All the gradients come from one backward pass, so every edge is scored with two forward passes and one backward pass.
- Prunes the least important edges and keeps the top $k$ by absolute attribution score, sweeping over $k$ to draw a ROC curve.
- Finds that on the IOI and Greater-Than tasks EAP has the maximal area under the ROC curve of the methods compared, while ACDC with the KL divergence metric is better on the Docstring task. The paper concludes that EAP is competitive with ACDC on recovering circuits at a far lower computational cost.
- Finds that the approximation is weak: on the Docstring task the attribution scores have $R^2 = 0.27$ against activation patching scores, and the line of best fit has gradient $0.531$, so EAP overestimates the effect by about a factor of two.
- Finds that running ACDC on the subgraph that EAP keeps improves the true-positive and false-positive rates on the Docstring task, and suggests running EAP first and ACDC after it.

## Limits

The experiments are on two tasks of GPT-2 small and on the Docstring task of a 4-layer attention-only transformer, and the ground truth is the circuit that earlier work found by hand, which the paper says is imperfect. The method uses the task-specific metrics rather than the KL divergence, because the gradient of the KL divergence is zero at the clean input. Attribution patching is a local linear approximation: it overestimates the effect where the curve between the clean and the corrupted activation is concave (Section 5.1), and it is zero for the KL divergence at the clean input, so the paper uses the task-specific metrics.
