---
type: assumption
summary: The operands of a decimal addition instance are written least significant digit first, so the addition can be carried out from the least significant end.
axis: data
source: "[[mcleish2024transformers]]"
locator: "Section 3, Experimental Setup"
review: draft
---

The input string writes each operand with its least significant digit first, so the first digit the model reads after the operands begin is the units digit. A model trained under this condition can compute the addition the way it is done on paper, starting from the least significant end and propagating the carry upwards, one position at a time.

```quote
Following prior work (Zhou et al., 2023; Zhou et al., 2024; Shen et al., 2023; Kazemnejad et al., 2023; Lee et al., 2023), inputs are formatted least significant digit first, e.g. $98282+3859172=2787472$. Unlike prior work, we do not add any padding between digits (Shen et al., 2023) and do not pad any numbers with zeros, neither in the case of carry digits (Zhou et al., 2024), nor to make all operands the same length (Shen et al., 2023).
```

## Remarks

- The condition fixes the order of the digits and, in the source that states it, comes with no padding: the paper says it adds no padding between digits and pads no numbers with zeros, neither for carry digits nor to make all operands the same length — both departures from prior work it names. It says nothing about the encoding of the positions or the order in which the answer is written.
- The two presentations of the same sums differ in what they ask of a program. With the operands least significant first, the digits of the answer are consumed in the order the algorithm produces them, each digit needing only its own position's digits and the carry from the previous position ([[lee2023teaching]], Lemma 2); with the operands most significant first and the answer most significant first, the first output digit must have access to all digits of both operands ([[lee2023teaching]], Lemma 1), and in the index-hint versions of the two orders that [[zhou2023what]] compares, the forward-order [[RASP-L program]] is much longer than the reverse one (Section 5.1).
- [[mcleish2024transformers]] and [[lee2023teaching]] train under this condition; the forward-order comparison of [[zhou2023what]] and the [[Reversing the output digits makes small-transformer addition local and sample-efficient|reverse output]] result of [[lee2023teaching]] compare it against the most-significant-first presentation.