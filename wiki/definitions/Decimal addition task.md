---
type: definition
kind: object
axis: [data, target]
aliases: [Multi-digit addition task, Decimal addition]
summary: The synthetic task of adding two integers written as decimal digit sequences, trained or tested on pairs whose operands have at most a given number of digits.
source: "[[zhou2023what]]"
locator: "Appendix B"
review: draft
---

The **decimal addition task** is the [[algorithmic reasoning tasks|algorithmic reasoning task]] whose instance is a pair of integers written in base 10, and whose answer is their sum written in base 10. The model is trained on pairs whose operands have at most some number of digits and evaluated on pairs with more. A *hard carry instance* of a given length is a pair whose addition propagates a carry through a chain of that many consecutive digit positions, as $381 + 619 = 1000$ does for a chain of $3$; under *easy carry* the two operands are sampled randomly and independently, which in expectation produces only short carry chains.

```quote
We evaluate addition in two settings: “easy” carry and “hard” carry. In easy carry, the two numbers are sampled randomly and independently— this is what is typically done in the literature. [...] We thus also test “hard” carry instances, where we constrain the examples to have the longest possible carry chain for the given length. For example, a hard carry instance of length $3$ is $381+619=1000$, which requires the model to compute the carry over a chain of $3$ digit positions.
```

## Remarks

- The condition fixes the data and the target together: the instances are the pairs of digit sequences and the answer is their decimal sum. It says nothing about how the pair is presented: the sources below present it in forward order, most significant digit first, or in reverse order, least significant digit first, with or without index hints, and the two presentations need programs of different lengths in [[RASP-L program]] ([[zhou2023what]], Section 5.1).
- It is distinct, as the wiki reads it, from the [[Modular addition task]] and from the [[Free-response addition task]]: there the operands are residues given as single symbols or sums of several operands, and there is no carry chain whose length grows with the input. None of the sources of this note makes this comparison; it is a distinction between the tasks as the linked notes define them.
- The task is the one most of the pages on [[Length generalization (definition)|length generalization]] in arithmetic use; [[zhou2023what]] gives the training recipe it uses, tokenizing every character and drawing each training length uniformly from 1 to the maximum, padding the two numbers with leading zeros to a common length (Appendix B). The domain of the operands is narrower in [[jelassi2023length]], which samples pairs of strictly positive integers (Section 2); the cited source does not say whether an operand may be $0$.