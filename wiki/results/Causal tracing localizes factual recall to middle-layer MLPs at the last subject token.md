---
type: result
summary: In GPT-2 XL, GPT-J, GPT-NeoX and smaller GPT-2 models, causal tracing finds an early site of strongly causal states in middle-layer MLPs at the last subject token and a late site dominated by attention.
rigor: empirical
provenance: published
source: "[[meng2022locating]]"
locator: "Section 2.2 and Appendix B"
assumes: ["[[CounterFact]]", "[[Causal tracing]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Localized factual recall]]"]
review: draft
---

On a sample of 1,000 [[factual association|factual prompts]] that GPT-2 XL (1.5B parameters) completes correctly, [[causal tracing]] over the model's hidden states finds two sites with strong average indirect effects. At an early site, at the last token of the subject, the effect of restoring a single state reaches an average indirect effect of 8.7% at layer 15, out of an average total effect of 18.6%; at that site the MLP contributions peak at 6.6% against 1.6% for attention. At a late site, at the final token before the prediction, attention dominates.

Appendix B reports the same early site, with the peak at different layers, in GPT-J (6B), GPT-NeoX (20B), GPT-2 Medium and GPT-2 Large. The paper also reports that severing the MLP computations at middle layers removes the causal effect of the lower-layer states at the early site, while severing attention does not.

```quote
We compute the average indirect effect (AIE) over 1000 factual statements (details in Appendix B.1), varying the mediator over different positions in the sentence and different model components including individual states, MLP layers, and attention layers.
Figure 2 plots the AIE of the internal components of GPT-2 XL (1.5B parameters). The ATE of this experiment is 18.6%, and we note that a large portion of the effect is mediated by strongly causal individual states (AIE=8.7% at layer 15) at the last subject token. The presence of strong causal states at a late site immediately before the prediction is unsurprising, but their emergence at an early site at the last token of the subject is a new discovery.
```

## Method

The prompts are drawn from CounterFact by greedy generation: the authors keep the text up to but not including the correct object, and sample 1,000 prompts that GPT-2 XL completes correctly. The corrupted run adds Gaussian noise to the embeddings of the subject tokens, with a scale three times the empirical standard deviation of the token embeddings, and each prompt is run ten times with fresh noise. For the MLP and attention decompositions, the authors restore runs of ten consecutive layer contributions rather than a single state, because single MLP or attention contributions have negligible effect on their own.

## Remarks

The statement is about where the information is carried in the forward pass, as measured by causal tracing; it is not a claim that editing the same layer is the best way to change the fact, and [[hase2023does]] finds that the tracing effect does not predict which layer is best to edit. Appendix B.4 reports cases in which the last subject token is not the decisive token, for example when a multi-word subject is better represented by an earlier word; the statement is about the average over prompts.
