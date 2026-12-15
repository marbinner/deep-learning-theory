---
type: paper
title: "Teaching Arithmetic to Small Transformers"
authors: [Nayoung Lee, Kartik Sreenivasan, Jason D. Lee, Kangwook Lee, Dimitris Papailiopoulos]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2307.03381"
summary: Shows that reversing the output digits and writing intermediate steps in the training data make small transformers learn decimal addition with far fewer examples, and that balancing the carry-ons in the training data raises accuracy.
review: draft
---

## What it shows

- Reports that training a small decoder-only transformer on plain decimal addition plateaus slightly above 85% accuracy even with 10,000 examples, while reversing the output digits, least significant first, learns addition perfectly after a phase transition between 1000 and 4000 samples (Section 4).
- Proves two lemmas: an algorithm that outputs the digits of a sum most significant first must access all digits of the operands from the first output, while an algorithm that outputs them least significant first needs only the two digits at each position and the carry-on from the previous position (Section 4, Lemmas 1 and 2; proofs in Appendix A).
- Reports that structured sampling, balancing the number of digits and the number of carry-ons in the training set, raises accuracy over uniform sampling on 3-digit addition (Section 3, Figure 2).
- Reports that chain-of-thought style training data, writing the digit-wise sum and the carry of each step into the output, reaches perfect accuracy with fewer examples than the reverse format: 2000 samples for the simplified scratchpad and 1000 for the detailed scratchpad (Section 6.1, Figure 5).
- Reports that the advantage of the reverse and scratchpad formats grows with the number of digits, and that fine-tuning a model trained on k-digit addition to k+1 digits needs relatively few samples in those formats while the plain format needs more as the digits grow (Section 7).

## Limits

The experiments train small transformers, NanoGPT with about 10.6 million parameters, from scratch on synthetic addition up to 10 digits, with character-level tokenization and absolute position encoding; the paper does not study length generalization beyond the training digit counts it tests, and the lemmas are about algorithms, not about what training finds. The scratchpad formats are changes to the training data, not to the architecture, and the paper reports that fine-tuning with non-standard formatting can interfere with performance on other tasks.