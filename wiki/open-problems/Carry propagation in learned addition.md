---
type: open-problem
summary: "How does the longest carry chain seen in training limit the length of numbers a transformer can add reliably?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a decoder-only transformer trained by next-token prediction on [[decimal addition task|decimal addition]] written most significant digit first, how does the exact-match accuracy on test instances whose carry chain is longer than any carry chain in training depend on the longest carry chain the training instances contain, and how does that dependence change with the length of the test instances?

## The question

No paper states this question as one conjecture, so there is no conjecture to embed here. What the sources give are observations at single points of the space of training distributions. Forward decimal addition with index hints does not length-generalize on hard carry instances — instances whose carry chain is longer than any carry chain in training — while reverse addition does, and balanced carry sampling, which puts long carry chains into the training distribution, makes forward addition length-generalize ([[Balanced carry sampling makes forward decimal addition length-generalize]]); in an encoder trained on five-digit sums, almost every failure on twenty-digit sums is on an addition with at least three carries in total, and separately on one with at least two consecutive carries, and larger values of either have no further impact ([[Addition failures concentrate on sums with long carry chains]]). As I read these sources, none of them is a statement about how the accuracy on long-carry instances depends on the carry-chain distribution of the training data: the first varies the distribution but reports one training length against one test length, and the second varies neither, relating the counts on the instances to the accuracy of one trained model. What is missing for a precise statement, as I read the sources, is a model of trained addition in which the longest carry chain seen in training and the length of the test instances can be varied independently, with the accuracy on long-carry instances predicted from those two numbers.

The question also has to say which presentation of the task it is about. The sources show that the forward order, most significant digit first, and the reverse order, least significant digit first, behave differently — the forward algorithm needs a carry propagated through all input digits, which a [[RASP-L program]] expresses only in a much longer program than the reverse one ([[zhou2023what]], Section 5.1) — and that the position representation changes what generalizes ([[Abacus embeddings extend trained decimal addition from 20 to 120 digits]]). It is my reading, not a claim of any source, that a solution should therefore name the presentation and the position representation it studies, or say what the law is for each.

```figure
id: carry-chain-length-and-learned-addition
title: The longest carry chain seen in training against the length of the test instance
about: A schematic of the question, not a measurement. The horizontal axis is the longest carry chain in the training instances, the vertical axis the length of the test instance, and the shaded region the test instances whose carry chain is longer than any carry chain in training. The arrow is the direction the sources explore: balanced carry sampling lengthens the carry chains of the training distribution until forward addition length-generalizes on the hard carry instances.
frame: 0 .. 16 | 0 .. 7
region: (5,0) (16,0) (16,7) (5,7) | | grey
text: (10.5,0.5) | test instances whose carry chain is longer than any in training | grey
arrow: (1.5,1) (14.5,6) | the training carry chains lengthen | right
dot: (4,1.5) | uniform sampling: short chains | above
dot: (10,5) | balanced sampling: chains up to the question length | above
```

## What is known

The partial results are observations at single points, each in one presentation and one model family.

![[Balanced carry sampling makes forward decimal addition length-generalize]]

In a decoder-only transformer trained on decimal addition with index hints, forward addition shows no length generalization on hard carry instances while reverse addition does, and balanced carry sampling makes forward addition length-generalize even under the hard carry evaluation, which the source calls the first instance of strong length generalization on decimal addition for transformers trained from scratch.

![[Addition failures concentrate on sums with long carry chains]]

In an encoder trained on five-digit sums, almost every failure on twenty-digit sums is on an addition with at least three carries in total, and separately on one with at least two consecutive carries, and larger values of either count have no further impact on the accuracy.

![[Abacus embeddings extend trained decimal addition from 20 to 120 digits]]

A decoder-only transformer with Abacus embeddings trained on operands of at most 20 digits extrapolates to addition problems with operands up to 120 digits, which the source reports as a state-of-the-art generalization factor of $6\times$; the source's account of the prior failures is the position representation, not the carry.

![[Reversing the output digits makes small-transformer addition local and sample-efficient]]

An algorithm that outputs the digits of a sum least significant first needs only the two digits at each position and the carry-on from the previous position, and a small transformer trained on reversed outputs passes a phase transition between 1000 and 4000 samples, after which it adds three-digit numbers perfectly, where plain training plateaus slightly above 85%.

The sources state each result separately. [[lee2023teaching]] proves that an algorithm that outputs the digits of a sum least significant first needs only the two digits at each position and the carry-on from the previous position, and that an algorithm that outputs them most significant first needs access to all digits of both operands (Lemmas 1 and 2). [[zhou2023what]] reads the same forward/reverse asymmetry as RASP-L program length: the forward algorithm needs a carry propagated through all input digits, which a [[RASP-L program]] expresses only in a much longer program, and presents balanced carry sampling as one lever the [[RASP generalization conjecture]] suggests — more training diversity, so that shortcut programs can no longer fit the training set — reporting that it unlocks forward length generalization under the hard carry evaluation (Section 5.1); the paper does not claim the result confirms the conjecture. Neither paper relates the longest carry chain in training to the accuracy on longer-carry instances.

## What a solution would have to show

A solution would have to state, for a named presentation of decimal addition and a named position representation, how the exact-match accuracy on test instances whose carry chain exceeds the training maximum depends on the longest carry chain seen in training and on the test length, with the two varied independently. Three things the sources leave out are what such a statement must settle:

1. **The carry-chain distribution of the training data as the variable.** [[Balanced carry sampling makes forward decimal addition length-generalize]] varies the distribution but at one training length against one test length, and reports the accuracy at test length 50 for training lengths up to 40; [[Addition failures concentrate on sums with long carry chains]] relates the counts on the instances to one trained model without varying the distribution. A law must say what happens when the longest carry chain in training grows through the whole range of carry chains a test instance can have, and at test lengths beyond 50.
2. **The presentation and the position representation.** The forward and reverse orders behave differently ([[Balanced carry sampling makes forward decimal addition length-generalize]], [[Reversing the output digits makes small-transformer addition local and sample-efficient]]), and the position representation changes what generalizes ([[Abacus embeddings extend trained decimal addition from 20 to 120 digits]]). A statement must name both, or give the law for each.
3. **A mechanism, not only a distribution.** The [[RASP generalization conjecture]] says a diverse training distribution can make forward addition length-generalize, but it is a conjecture about which tasks length-generalize, not a prediction of an accuracy; the element-wise addition test of [[jelassi2023length]] rules out carry propagation as the reason relative encodings extrapolate. It is my reading, not a claim of the source, that a statement about carry chains must therefore say what in the trained model the carry chains act on.

## Approaches tried

- **Balanced carry sampling** ([[zhou2023what]], Section 5.1). Sample the length of the carry chain uniformly between 0 and the question length, then a question with that carry chain, instead of sampling the two summands independently. It went as far as length generalization of forward addition under the hard carry evaluation, which the source calls the first instance of strong length generalization on decimal addition for transformers trained from scratch, and stopped at one training length against test length 50: it does not say how the accuracy depends on the longest carry chain in training, and it does not vary the test length.
- **Reversing the output digits** ([[lee2023teaching]], Section 4; [[zhou2023what]], Section 5.1). Train on the answer written least significant digit first, so the model learns a local function of the two digits and the carry-on. It went as far as a phase transition between 1000 and 4000 samples after which reverse-format training adds three-digit numbers perfectly, and as far as length generalization of reverse addition on hard carry instances, and stopped at the reversal: [[lee2023teaching]] does not study length generalization beyond its training digit counts (Section 7). My reading is that the reversal changes the order of the output rather than the carry-chain distribution of the training data; the paper does not say this.
- **Position representations** ([[mcleish2024transformers]], Sections 3.1 and 3.2; [[jelassi2023length]], Section 3). Abacus embeddings, which give every digit of the same significance the same learned position embedding, extend trained addition from 20 to 120 digits, a $6\times$ extrapolation ([[mcleish2024transformers]], Section 1); relative position embeddings let an encoder trained on five-digit sums reach 99.9% on ten-digit and 98.3% on fifteen-digit sums, while absolute embeddings reach at most 3.1% on six-digit sums and 0% beyond ([[jelassi2023length]], Section 3). It went as far as the $6\times$ extrapolation of the Abacus embeddings, and stopped at the position representation. Each of these two papers varies the position representation at a fixed training distribution: [[mcleish2024transformers]] stratifies its training set by operand-length pair and does not vary the carry-chain distribution (Section 3), and [[jelassi2023length]] does not vary it either; and [[jelassi2023length]]'s own element-wise addition test shows that the gain of its relative encodings is not about carry propagation (Section 6.1).
- **Scratchpads** ([[lee2023teaching]], Section 6.1). Writing the digit-wise sum and the carry of each step into the output reaches perfect accuracy with fewer examples than the reverse format, 2000 samples for the simplified scratchpad and 1000 for the detailed one. It went as far as sample efficiency within one digit count, and stopped there: the paper does not study length generalization beyond its training digit counts, and the scratchpad changes the training data, not the architecture.