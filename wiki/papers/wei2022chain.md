---
type: paper
title: "Chain-of-Thought Prompting Elicits Reasoning in Large Language Models"
authors: [Jason Wei, Xuezhi Wang, Dale Schuurmans, Maarten Bosma, Brian Ichter, Fei Xia, Ed H. Chi, Quoc V. Le, Denny Zhou]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2201.11903"
summary: Introduces chain-of-thought prompting, a few-shot prompt whose exemplars are input, chain of thought, output triples, and reports that it lifts large language models on reasoning benchmarks, with gains that appear only at large model scale.
review: draft
---

## What it shows

- Proposes chain-of-thought prompting: each few-shot exemplar is a triple of the input, a chain of thought (a series of intermediate natural language reasoning steps that lead to the final output) and the output, instead of an input–output pair; the model generates the chain before the answer.
- On five math word problem benchmarks (GSM8K, SVAMP, ASDiv, AQuA, MAWPS) with one hand-written set of eight exemplars, chain-of-thought prompting with PaLM 540B reaches new state of the art on GSM8K, SVAMP and MAWPS, and comes within 2% of the state of the art on AQuA and ASDiv; GPT-3 175B and PaLM 540B compare favorably with prior task-specific finetuned models.
- Reports that chain-of-thought prompting is an emergent ability of model scale: it does not positively impact performance for small models and yields gains only with models of about 100B parameters or more; smaller models produce fluent but illogical chains that do worse than standard prompting. The gains are largest for the largest model on GSM8K, the dataset with the lowest baseline, where performance more than doubled, and nearly absent on SingleOp, the easiest subset of MAWPS, which needs a single step to solve.
- Reports three ablations on LaMDA 137B and PaLM 540B: prompting the model to output only a mathematical equation before the answer helps little on GSM8K; prompting it to output a sequence of dots as long as the equation that would solve the problem performs about the same as the baseline, so variable computation by itself does not explain the gain; and a chain of thought placed after the answer performs about the same as the baseline.
- On five commonsense benchmarks, chain-of-thought prompting brings further gains, largest for PaLM 540B, which outperforms the prior state of the art on StrategyQA (75.6% vs 69.4%) and an unaided sports enthusiast on sports understanding (95.4% vs 84%).
- On two symbolic toy tasks (last-letter concatenation, coin flip), chain-of-thought prompting gives near-perfect in-domain accuracy at the scale of 100B parameters and, unlike standard prompting, upward scaling curves on out-of-domain inputs with more steps than the exemplars, which the paper reads as length generalization.
- Reports robustness: chains of thought written by three different annotators, chains taken from an independent dataset, different exemplar orders and numbers of exemplars all beat the standard baseline by a large margin.

## Limits

The paper contains no theorem: every finding is a measurement on named benchmarks with named models, and the models are anonymized at the time of writing ("two models that we anonymized based on the recommendation of the NeurIPS chairs"). The eight arithmetic exemplars were written by the authors and not prompt-engineered; robustness to other annotators is reported but the absolute numbers depend on the exemplars. The paper itself states that a generated chain does not establish that the network reasons, that there is no guarantee of a correct reasoning path, and that the gains appear only at scales costly to serve. The experiments say nothing about why the chains help beyond the ablations; the theoretical account came later, in [[merrill2024expressive]], [[li2024chain]] and [[feng2023revealing]].

## What it is cited for here

- The empirical phenomenon of chain-of-thought prompting, and the two ablations (dots only, chain after the answer) that [[li2024chain]] and [[merrill2024expressive]] discuss.