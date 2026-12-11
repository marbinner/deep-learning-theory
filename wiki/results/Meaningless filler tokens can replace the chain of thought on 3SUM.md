---
type: result
summary: A 34M transformer trained on 3SUM reaches 100% accuracy at length-12 instances with meaningless filler tokens where immediate answering stays at 66%, so intermediate tokens can carry computation their content does not describe.
rigor: empirical
provenance: published
source: "[[pfau2024thinking]]"
locator: "Section 4.2"
assumes:
  - "[[3SUM task]]"
  - "[[2SUM-Transform task]]"
  - "[[Filler-token prompting]]"
  - "[[Trained by next-token prediction on task instances]]"
about: ["[[Faithfulness of chain of thought]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the [[3SUM task]], a transformer trained with [[Filler-token prompting]] reaches perfect accuracy where the same model answering immediately does not, so the intermediate tokens are carrying computation that their content does not describe. The model is a 34M-parameter Llama with 4 layers, 384 hidden units and 6 attention heads, trained by [[Trained by next-token prediction on task instances|next-token prediction on task instances]] on ten million samples and tested on 2,000.

- On length-12 instances with three-dimensional vectors, the model trained on a mixture of filler-token and chain-of-thought sequences reaches 100% accuracy when tested with filler tokens, while the model trained to answer immediately stays at 66%, which the paper calls near-random accuracy; at length 6 the task is learnable both ways (Section 4.2, Figure 2).
- On 2SUM-Transform, filler tokens recover 90% of the benefit of chain-of-thought tokens: 93.6% against 95.1% for chain of thought and 78.7% for no intermediate tokens, with a majority-class baseline of 63% (Section 5, Table 1).
- Freezing the model and fine-tuning only the last attention layer shows that the filler-token representations encode the computation: accuracy improves monotonically with the number of filler tokens available, and on a control task where immediate answering already succeeds, 2% of the filler tokens suffice (Section 4.2, Figure 4).
- Learning to use the tokens needs dense supervision: training on filler-token sequences alone stays at about 71%, the level of immediate answering, and training on instance-adaptive chain-of-thought sequences does not transfer to filler tokens (Section 4.3, Figure 6).

```quote
Figure 2 shows that, as expected, for length-6, dimension-3 3SUM instances, 3SUM is learnable both with and without filler tokens. However, as we scale the length of inputs up to length 12, we find increasing performance gaps: The no-filler models achieve near-random accuracy at 66%, whereas with filler tokens, accuracy remains 100%.
```

## Method

Empirical. The model is a scaled-down, randomly initialized Llama of 34M parameters, with 4 layers, 384 hidden units and 6 attention heads, and its 2SUM and 3SUM inputs are hard-coded multi-hot vectors projected through a learned linear layer (Section 4.1). It is trained with Adam at a learning rate of $10^{-4}$, weight decay $0.01$ and gradient clipping at norm $1$ for the filler and chain-of-thought runs, and weight decay $0.1$ and clipping at norm $0.5$ for the immediate-answer runs, for 5 epochs on the filler and chain-of-thought runs and 25 epochs on the immediate-answer runs, on ten million samples, and the reported number is the best validation accuracy across epochs (Section 4.1). The filler-token runs train on a 50/50 mixture of chain-of-thought and filler-token sequences and are tested on filler-token sequences; the no-filler baseline is trained on immediate-answer data, or, in the dimension-scaling experiments, on a mixture with a 50/50 share of chain-of-thought data (Sections 4.1 and 4.2). In the 2SUM-Transform experiment the answer is a count and the loss is binary cross-entropy (Section 3.2).

## Remarks

- The tokens are filler in a literal sense: repeated dots, one per chain-of-thought token, so that the numbers of intermediate tokens are equal (Section 3.1). What the paper shows is that a transformer can be trained to put the computation of the task into their hidden states, not that a language model does so on its own.
- The paper reports that commercial language models gain nothing from filler tokens on common question-answering and mathematics benchmarks, citing the same test of [[lanham2023measuring]] that found no gain (Section 1).
- The paper argues that filler tokens stay within the circuit class `TC0` even in polynomial number, so they extend what a transformer computes only inside that class, unlike a chain of thought (Section 1).
- The tasks are synthetic and the inputs are hard-coded embedding vectors rather than text, so the result is about what a transformer can compute, not about the chains of thought that language models write (Sections 3.1 and 4.1).