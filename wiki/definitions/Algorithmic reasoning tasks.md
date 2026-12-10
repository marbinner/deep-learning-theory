---
type: definition
kind: object
axis: [data, target]
summary: An algorithmic reasoning task is a synthetic sequence-to-sequence problem whose answer is computed from the input by a fixed rule, such as copying, sorting or addition.
review: draft
---

An **algorithmic reasoning task** is a synthetic sequence-to-sequence problem over a finite alphabet: the input is a problem instance, the output is its answer, and the answer is computed from the input by a fixed rule whose number of steps grows with the length of the input. Copying or reversing a string, sorting a list, adding or multiplying two numbers, deciding the parity of a bit string, and the tasks of SCAN and PCFG are of this kind. A model is trained on instances and tested on instances of the same kind; a result that studies length generalization trains on instances up to a length threshold and tests above it, and reports exact-match accuracy.

## Remarks

- The condition fixes the data and the target together: the instances are the inputs and the rule that computes the answer is the target, and neither is a natural distribution.
- The papers of this page use three different suites of such tasks, so a result stated for one is not stated for another. [[kazemnejad2023impact]] use ten tasks in three groups, among them copying, reversing, addition, polynomial evaluation, sorting, summation, parity, LEGO, SCAN and PCFG (Section 3, Table 1). [[ruoss2023randomized]] use fifteen tasks grouped by the Chomsky hierarchy, among them even pairs, parity check, cycle navigation, reverse string, duplicate string, binary addition, binary multiplication and bucket sort (Section 4). [[zhou2023what]] use seven, among them count, mode, copy with unique tokens, copy with repeating tokens, sort, addition and parity (Section 4); Boolean AND is a separate task, trained and tested at length 20, used in the comparison with the min-degree interpolator (Section 6.1, Appendix B).
- The tasks are presented to a model as text, so the alphabet is a set of tokens and the length of an instance is its number of tokens.
