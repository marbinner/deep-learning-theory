---
type: result
summary: On multi-digit multiplication, logic grid puzzles and a dynamic-programming problem, the accuracy of GPT-3, ChatGPT and GPT-4 falls from near perfection to zero as the size of the problem grows.
rigor: empirical
provenance: published
source: "[[dziri2023faith]]"
locator: "Section 3.1, Figure 2"
assumes: ["[[Multi-step compositional task (definition)]]"]
unreported: [initialization, objective, algorithm]
excludes: ["[[Compositional generalization (definition)]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On three [[Multi-step compositional task (definition)|multi-step compositional tasks]] — multi-digit multiplication, Einstein's logic-grid puzzle and a dynamic-programming problem — the zero-shot and few-shot accuracy of GPT-3, ChatGPT and [[GPT-4]] falls from near perfection to zero as the problem size grows, measured either by the number of digits, houses and attributes or sequence length, or by the average parallelism of the computation graph. Off the shelf, ChatGPT and GPT-4 reach 55 and 59 per cent on three-digit by three-digit multiplication, which the source compares with the ease with which a person solves it (Section 1). After exhaustive fine-tuning of GPT-3 — on all enumerations of the multiplication and dynamic-programming instances up to a maximum size, and on a subset of the puzzles up to four houses and four attributes — accuracy is near perfect on the sizes seen in training and falls sharply on instances whose computation graphs are deeper or wider than those in training, and training on question-scratchpad pairs instead of question-answer pairs does not remove the fall. The finding is that these models do not generalize compositionally on these tasks, and that the size of the computation is what predicts the failure.

```quote
As shown in Figure 2, task performances deteriorate significantly from near perfection to zero with increasing complexity when measured by either problem size (Figure 2(a))or average parallelism (Figure 2(b)).
```

## Method

The models are GPT-3 (text-davinci-003), ChatGPT (GPT-3.5-turbo), GPT-4, FlanT5 and LLaMa, evaluated zero-shot and few-shot through the OpenAI API between January and May 2023, and GPT-3 is fine-tuned on the tasks (Section 3, Appendix B). For question-answer fine-tuning the source trains for 14, 12 and 4 epochs on multiplication, the puzzle and the dynamic-programming problem, with a batch size of about 0.2 per cent of the training set and a learning-rate multiplier of 0.2; for question-scratchpad fine-tuning, for 16, 8 and 2 epochs. Each model is evaluated on 500 test examples. The multiplication fine-tuning set is every product of two numbers of up to four digits whose digit counts multiply to at most nine, about 1.8 million pairs; the dynamic-programming set is all problems of up to five elements; the puzzle set is a subset of the instances with at most four houses and four attributes (Section 3.1). The source does not name the optimizer or the loss of the fine-tuning and does not report the initialization, so those three parts are listed as unreported.

## Remarks

- The test instances are outside the region of the computation graphs that were trained on, and the source calls them out-of-distribution: instances with deeper or wider graphs and with more digits in the output than any in training (Section 3.1).
- The paper also reports an analysis of why some predictions are partially right: full computation subgraphs of a test instance occur more often in the training data for the instances the model gets right (Section 3.2.2), and single-step operations are mostly correct while the share of correct nodes falls to zero with the layer of the graph (Section 3.2.3). These are analyses of the errors, not the accuracy finding.
- The paper argues that errors compound exponentially with the number of independent steps or iterations, in Propositions 4.1 and 4.2: Proposition 4.1 assumes that the estimator of the full computation is perfect, that the full computation has low collision with a collision rate bounded by a constant much less than one, and that the errors of the one-step estimator are independent, and Proposition 4.2 assumes that the probability of recovering from a mistake is at most a constant (Section 4). That argument is not part of this empirical finding.
