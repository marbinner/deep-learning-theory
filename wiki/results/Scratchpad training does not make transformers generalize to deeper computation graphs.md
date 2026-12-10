---
type: result
summary: Fine-tuning GPT-3 on question-scratchpad pairs leaves it near perfect on the computation graphs seen in training and failing on graphs that are deeper or wider, as with question-answer pairs.
rigor: empirical
provenance: published
source: "[[dziri2023faith]]"
locator: "Section 3.1"
assumes: ["[[Multi-step compositional task (definition)]]"]
unreported: [initialization, objective, algorithm]
excludes: ["[[Compositional generalization (definition)]]"]
architectures: ["[[Transformers]]"]
review: draft
---

GPT-3 was fine-tuned on pairs of a question and the linearized computation graph that solves it, for the three [[Multi-step compositional task (definition)|multi-step compositional tasks]] of the source, and evaluated on instances whose computation graphs are deeper or wider than any in training. It reaches near-perfect accuracy on the graphs it was trained on and fails on the held-out ones, as it does when it is fine-tuned on question-answer pairs without the intermediate steps. Emitting the steps of the computation therefore does not by itself give the model the ability to compose them in a combination it has not seen.

```quote
The results, presented in Figure 5(b), show that once again GPT3 achieves near-perfect performance on in-distribution, but fails entirely in generalizing to OOD cases—in particular, wider or deeper computation graphs.
```

## Method

The models and the splits are those of the source's Section 3.1: GPT-3 (text-davinci-003) fine-tuned for 16, 8 and 2 epochs on multiplication, the puzzle and the dynamic-programming problem, with a batch size of about 0.2 per cent of the training set and a learning-rate multiplier of 0.2, and 500 test examples per model (Section 3.1, Appendix B). The fine-tuning pairs are a question and a linearization of the computation graph, which is a topological ordering of the nodes (Section 2.1). The source does not name the optimizer or the loss and does not report the initialization, so those parts are listed as unreported.

## Remarks

- The source tests the same idea by prompting, with a scratchpad in the few-shot context: the prompt raises accuracy above the zero-shot setting, but the gain falls to zero as the problem grows (Section 3.1).
- The result is about the three tasks and the models the paper had access to; the paper says it could not push the empirical limits further, for lack of compute and access to larger models (Section 5).
- That a chain of thought enlarges what a fixed-depth transformer can compute is a statement about expressivity, not about the ability of a trained model to generalize to a new composition; see [[Chain-of-thought expressivity]].
