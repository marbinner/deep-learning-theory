---
type: result
summary: A looped transformer trained with step-dependent supervision on the final answer length-generalizes from 20 training digits to near-perfect parity at 40 digits, where next-token prediction fails.
rigor: empirical
provenance: published
source: "[[fan2025]]"
locator: "Section 6.2"
assumes: ["[[Algorithmic reasoning tasks]]", "[[Training on shorter sequences than the test sequences]]", "[[Bounded-precision state]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization, objective, algorithm]
about: ["[[Looped transformers]]"]
review: draft
---

Train a decoder-only transformer that loops one decoder block, with the original input injected at every loop and no positional encoding, on [[algorithmic reasoning tasks]] whose solution is a loop of a [[RASP-L program]] repeated $T(n)$ steps — the $n$-RASP-L class of the source — with cross-entropy on the final answer only, and evaluate it on instances longer than any seen in training: on parity, the model generalizes to more than 40 digits near perfectly when trained with up to 20 digits, while next-token prediction, trained to a matched effective depth, fails when tested ten tokens past its maximum training length on addition and copy ([[fan2025]], Section 6.2). The number of loops is fixed during training to the number of steps the task needs and chosen at test time by the source's stopping rules.

```quote
Our looped training significantly improves the length generalization performance. For example, for Parity, it can generalize to more than 40 digits near perfectly when trained with up to 20 digits. Moreover, for tasks like addition and copy, where the next token prediction failed when tested on maximum training length $+10$, our looped model can still perform almost perfectly.
```

## Method

The models are decoder-only GPT-2 architectures without positional encoding (NoPE), with one decoder block looped for a number of steps that the training data gives: every training example carries its input, its output and the pre-defined number of steps $T(n)$ that solves it, and the loss is the cross-entropy of the answer after exactly that many loops (Sections 4.1 and 4.2). The input embeddings are added to the output embeddings of the previous loop at every step. The tasks are trained with a curriculum from the smallest length up to a maximum of 20 (Section 6.1.3); at test time the number of loops is either the oracle value from the data-generation rule or the step chosen by a confidence criterion over a batch of test sequences (Section 4.3). The exact-match accuracy of the whole output sequence is the measure. The parity result of the quote is Figure 4(a) of the source, trained up to 20 digits and tested at length 40.

## Remarks

- The finding is what the source reports for its models on these tasks; it is not a statement about every looped transformer. The source's own limitations (Section 7) say the $n$-RASP-L class does not support tasks that need several loops followed by each other, that training is limited by compute, and that the step-dependent supervision needs the ground-truth number of steps in the training data.
- The condition [[Bounded-precision state]] holds by construction: the tasks are the $n$-RASP-L tasks of the source, whose programs are over RASP-L operations with bounded-integer variables.
- The condition [[Training on shorter sequences than the test sequences]] holds: training lengths are at most 20 and the test lengths go past it.
- The objective, the algorithm and the regime are listed as unreported: the source gives the loss and the curriculum in Section 4.2 but does not record an optimizer or seed count in the sections this statement draws on, and the length distribution of the training data is task-specific (Section 6.1.1).
- The comparison with next-token prediction is at a matched effective depth: the baseline is trained with 20 times the depth of the looped block (Section 6.1.2).
- The source proves that parity, copy and addition have $n$-RASP-L solutions (Definition 3.1 and Propositions 3.2 to 3.4); that part is a construction, and this note records only the trained model's length generalization.
