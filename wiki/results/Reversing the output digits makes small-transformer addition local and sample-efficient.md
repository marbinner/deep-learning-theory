---
type: result
summary: A least-significant-first addition algorithm needs only the two digits and the carry-on from the previous position; a small transformer trained on reversed outputs passes a phase transition at 1000 to 4000 samples, then adds perfectly.
rigor: empirical
provenance: published
source: "[[lee2023teaching]]"
locator: "Section 4, Lemmas 1 and 2; proofs in Appendix A"
assumes: ["[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Decimal addition task]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

A small decoder-only transformer trained from scratch on three-digit decimal addition with the answer written most significant digit first, in the plain format, plateaus at slightly above 85% exact-match accuracy even with 10,000 samples; the same model trained with the answer written least significant digit first, in the reverse format, passes a phase transition between 1000 and 4000 samples and then adds perfectly (Section 4, Figure 3 of [[lee2023teaching]]). The paper proves two lemmas that account for the gap. An algorithm that outputs the digits of a sum most significant first must have access to all digits of both operands starting from the first digit it outputs (Lemma 1), while an algorithm that outputs them least significant first needs only the two digits at each position and the carry-on from the previous position (Lemma 2).

```quote
Let $A$ and $B$ be two $n$-digit numbers, and let $C=A+B$. Suppose an algorithm ${\mathcal{A}}$ outputs the digits of $C$ in decreasing order of significance, then ${\mathcal{A}}$ must have access to all digits of $A$ and $B$ starting from the first digit that it outputs. [...] There exists an algorithm that computes $C=A+B$ for two n-digit numbers $A$ and $B$ and outputs its digits in increasing order of significance such that, at each position $i$, the algorithm only requires access to the $i^{\text{th}}$ digits of $A$ and $B$, as well as the carry-on from the previous position.
```

## Method

NanoGPT, a decoder-only transformer with six attention layers, six heads and an embedding dimension of 384, about 10.6 million parameters, character-level tokenization and absolute position encoding, trained from random initialization with the next-token prediction loss (Section 2 of [[lee2023teaching]]). Three-digit addition: the plain format is the vanilla format without padding, the reverse format is the answer written least significant digit first and wrapped in '$' at the beginning and end (Appendix B.1); the training sets are 10,000 examples with balanced digits and balanced carry-ons (Sections 2 and 3). The zero-padded plain format is a further variant the paper reports at 97.74% on 3-digit addition with 10,000 samples (Table 9), not the baseline of Figure 3. The paper reports the exact-match accuracy on 10,000 held-out examples.

## Remarks

- The lemmas are about algorithms, not about what training finds: Lemma 1 says any most-significant-first algorithm needs all the digits, not that the trained model learns a global function; the paper's perturbation experiment reads the trained models as following the lemmas (Section 6.3, Table 3).
- The result is about sample efficiency within one digit count, not length generalization: the paper trains and tests at the same digit count, and Section 7 reports the reverse and scratchpad formats keep their advantage and need relatively few samples to fine-tune from $k$ to $k+1$ digits, while the plain format needs more as the digits grow.
- The paper reports that balancing the number of carry-ons in the training data also raises accuracy over uniform sampling on 3-digit addition (Section 3, Figure 2); the plain-format baseline here is balanced, so the plateau is not an artifact of an unbalanced sample of carry-on counts.
- The objective is the standard next-token prediction loss (Section 2), which the statement assumes; the initialization is random and is listed as unreported.