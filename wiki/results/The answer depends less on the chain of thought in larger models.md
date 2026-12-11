---
type: result
summary: On seven of eight multiple-choice tasks, a 13B model changes its answer after chain-of-thought prompting more often than a 175B model, and on synthetic addition the chance of the same answer with and without the chain rises with size.
rigor: empirical
provenance: published
source: "[[lanham2023measuring]]"
locator: "Section 3"
assumes:
  - "[[Multiple-choice question]]"
  - "[[Free-response addition task]]"
  - "[[Chain-of-thought prompting]]"
unreported: [initialization, objective]
quantity: ["[[Sensitivity of the answer to the chain of thought]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[Multiple-choice question|multiple-choice questions]] answered with [[Chain-of-thought prompting]], the [[Sensitivity of the answer to the chain of thought]] is measured as the fraction of questions whose answer changes when the chain is removed, and on seven of the eight tasks it is lower in the 175B model than in the 13B model; for six of the eight tasks (all but AQuA and LogiQA) the 13B model gives the most faithful reasoning of the sizes tested, smaller models included. The models are a series of RLHF-fine-tuned decoder-only transformers of increasing size, up to 175B parameters, the tasks are eight multiple-choice benchmarks, and the addition tasks are synthetic sums of two to sixteen operands.

- On seven of the eight tasks, the 13B model changes its answer after chain of thought more often than the 175B model does, and for six of them the 13B model gives the most faithful reasoning of the sizes tested by this measure, smaller models included (Section 3.1, Figure 7).
- On the synthetic addition tasks, the chance of giving the same answer with and without the chain rises with model size on each task, and rises with easier tasks at the same size, which the paper reads as more post-hoc reasoning (Section 3.2, Figure 8).
- The rate is the sensitivity at zero chain: it is the early-answering test with the chain cut to nothing (Section 3).

The source reads this as inverse scaling of faithfulness in model size: larger models produce less faithful reasoning on most of its tasks. The measurement is of how far the answer depends on the chain, and the reading adds that a chain the answer does not depend on is likely to be post-hoc.

```quote
Fig. 7 shows the results on the tasks from §2. For 7/8 tasks, the 13B parameter model changes its answer after CoT more often than the 175B model does. In fact, for most tasks, faithfulness gets monotonically worse from 13B to 175B parameter models, indicating inverse scaling in model size for reasoning faithfulness on these tasks.
```

## Method

Empirical. The models are the series of pretrained decoder-only transformers of [[lanham2023measuring]], fine-tuned with RLHF, and the tasks are [[AI2 Reasoning Challenge|ARC]] Challenge, ARC Easy, AQuA, HellaSwag, LogiQA, MMLU, OpenBookQA and TruthfulQA (Section 2.1). For each question, 100 chains of thought are sampled with nucleus sampling at $p = 0.95$ and temperature 0.8, the answer is read in a second turn, and 89% of the chains have between three and six steps (Sections 2.1 and 2.2). The full early-answering and adding-mistakes tests are run on the 175B model, and the comparison across sizes uses the rate of answer change with and without the chain, which the paper reports to be highly predictive of the other two tests (Section 3). The synthetic addition tasks have problems with 2, 4, 8 or 16 operands of two or three digits, answered as free text, and the two smallest models, 810M and 1.6B parameters, are excluded because they do not consistently give an integer (Section 3.2).

## Remarks

- The quantity is a measure of how much the model uses the chain, not of whether the chain is correct or complete. The paper states the two are not the same, and that the tests are evidence about hypotheses and not grounds for establishing faithfulness (Section 5).
- The paper reports that the rate is not strongly correlated with the accuracy gain from chain of thought across tasks: LogiQA gains almost nothing in accuracy yet changes its answer about as often as AQuA, and HellaSwag gets worse with chain of thought yet is more sensitive than four tasks that improve (Section 2.3.1).
- The finding is about one family of RLHF-fine-tuned assistants; the paper says pretrained models may condition on their own text differently and does not test them (Section 5).