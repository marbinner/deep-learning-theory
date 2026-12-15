---
type: result
summary: Forward decimal addition with index hints does not length-generalize on instances whose carry chains are longer than any in training, while reverse addition does, and balanced carry sampling makes forward addition generalize.
rigor: empirical
provenance: published
source: "[[zhou2023what]]"
locator: "Section 5.1, Figures 6 and 16"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Trained to completion on the training distribution]]", "[[Decimal addition task]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
supports: ["[[RASP generalization conjecture]]"]
review: draft
---

Train a decoder-only transformer from scratch on [[decimal addition task|decimal addition]] written with index hints, in forward order (most significant digit first) or in reverse order (least significant digit first), on instances of up to a fixed length, and evaluate on instances of the same total length whose carry chain is longer than any carry chain in training — *hard carry* instances. A *carry chain* is a run of consecutive digit positions at which the addition of two digits together with the incoming carry produces a sum of 10 or more, so that a carry passes to the next more significant position, and its *length* is the number of positions it covers; the hard carry instance of length $3$ is `381+619=1000`, whose carry covers all $3$ positions (the source writes the example in the quote above). Forward addition shows no length generalization: at test length 50 its exact-match accuracy stays near zero for every training length up to 40 (Section 5.1, Figure 6(a) of [[zhou2023what]]). Reverse addition does generalize: most of its runs reach perfect exact match on 50-digit addition once the training length is greater than 40 (Figure 6(b)). When the training distribution is changed from independent uniform sampling of the two summands to *balanced carry sampling* — draw the length of the carry chain uniformly between 0 and the question length, then a question with that carry chain — forward addition length-generalizes even under the hard carry evaluation, which the paper calls the first instance of strong length generalization on decimal addition for transformers trained from scratch (Figure 16).

```quote
We find that index hints allow both forward and reverse addition to length generalize on “easy” carry. However, on “hard” carry questions that involve carry-chains longer than seen at training, reverse addition maintains strong length generalization while forward addition exhibits no generalization. [...] We see that this more careful training unlocks the model’s ability to length generalize on forward addition, even under the hard carry evaluation. To our knowledge, these results demonstrate the first instance of strong length generalization on decimal addition for Transformer models trained from scratch.
```

## Method

The model is a decoder-only transformer with learned positional embeddings, trained from scratch with the standard autoregressive loss; during training the context is packed with several independent samples of the task and randomly shifted, and at test time examples are evaluated without packing and shifting ([[zhou2023what]], Section 4.1). The paper trains all of its models to convergence on the train distribution where possible (Section 4.1), which is the experiments' instance of the [[Trained to completion on the training distribution]] condition this result assumes; the condition itself is stated by the paper for its conjecture (Section 2). The addition instances carry index hints on the summands (the source writes them as letters alternating with the digits), in forward or in reverse order. Under easy carry the two summands are sampled randomly and independently; under hard carry the examples are constrained to have the longest possible carry chain for the given length. The paper runs each experiment on 20 random seeds and reports the median of the runs (Appendix B); Figures 6 and 16 plot 20 individual runs at each test length and their median, for test length 50.

## Remarks

- The failure of forward addition is about carry chains longer than any in training: on *easy* carry, where uniformly sampled summands give only short carry chains, both orders length-generalize (Section 5.1, Figure 15). The statement therefore separates two properties of the training distribution: the range of lengths and the distribution of carry-chain lengths within a length.
- The paper reads the result through its conjecture: the forward algorithm needs a carry propagated through all input digits, which a [[RASP-L program]] can express only in a much longer program than the reverse one (Section 5.1, Listings 24 and 25), and balanced carry sampling is the diversity lever of the [[RASP generalization conjecture]]. The source itself states the connection as consistency with its claim, not as a proof.
- The optimizer is AdamW with a cosine learning-rate schedule and the weight decay and gradient clipping differ by task (Appendix B, Table 1); the wiki has no note for AdamW as a condition on the algorithm, so the optimizer is named here and the algorithm is not recorded as a condition.
- The initialization is not reported, so it is listed as unreported.