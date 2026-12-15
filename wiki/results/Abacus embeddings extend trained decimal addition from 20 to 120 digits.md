---
type: result
summary: A decoder-only transformer with Abacus embeddings and standard positional embeddings trained on at most 20-digit operands reaches state-of-the-art exact-match accuracy on addition up to 120 digits, a 6x extrapolation.
rigor: empirical
provenance: published
source: "[[mcleish2024transformers]]"
locator: "Section 1, Appendix A.5, Figure 10"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Decimal addition task]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [algorithm]
review: draft
---

Train a decoder-only transformer from scratch on decimal addition with operands of at most 20 digits written least significant digit first and without padding, the training set holding every length pair of operands up to 20 in equal measure (20 million stratified samples), the loss computed on the answer digits only; every digit of the same significance is given the same learned positional embedding, an offset within the number drawn randomly during training (Abacus embeddings), and combined with standard positional embeddings: the paper reports that models so trained reach state-of-the-art exact-match accuracy on addition problems with operands up to 120 digits, a generalization factor of $6\times$ over the previous $2.5\times$, and says that these are, to its knowledge, the longest sequences on which learned addition has been demonstrated (Section 1 of [[mcleish2024transformers]], Figure 1, depth-sixteen decoder-only models). A separate 120-digit demonstration (Appendix A.5) trains five looped transformer models — weight-tied decoder layers with input injection and progressive loss — with eight layers in the recurrent block and two recurrences, at offset randomization $k=101$; at 20-digit training these five models reach accuracies of 95% and above on same-length operands (Figure 10). The paper's account of the prior failures is that transformers cannot represent the exact position of a digit within a long sequence of digits, and the embeddings address exactly that (Section 1).

```quote
Our experiments indicate that this difficulty stems from their inability to clearly represent the exact position of a digit within a long sequence of digits. [...] Combining Abacus embeddings and standard positional embeddings, we observe dramatic improvements in accuracy such that models trained with at most 20 digit operands can generalize to problems with 120 digit operands. This represents a state-of-the-art generalization factor of $6\times$, with the previous state of the art being only $2.5\times$.
```

## Method

Decoder-only transformers trained from scratch on synthetic decimal addition, operands up to 20 digits, one GPU for one day; the paper's headline result of that setup is up to 99% accuracy on 100-digit addition problems (Section 1), and exact-match accuracy is averaged over three trials (Figure 1). The Abacus embeddings give each digit the positional embedding of its position within its own number, all digits of the same significance sharing one embedding, with the starting offset drawn from a uniform distribution over 1 to $k$, $k=100$ by default; at test time every number starts at offset 1 (Section 3.1). The 120-digit figure is the extrapolation the paper reports for the Abacus embeddings together with standard positional embeddings; the paper's own comparison in Figure 3 (left) is at 20-digit training and reports the mean exact match of three models.

## Remarks

- The paper itself says the Abacus embeddings are a variant of absolute positional embeddings and so technically cannot generalize beyond the relative positions seen during training; the extrapolation is enabled by the offset randomization hyperparameter $k$, which the paper varies in Appendix A.5 (Section 3.1).
- The result is about the position representation, not about the carry: the paper does not vary the distribution of carry-chain lengths in the training data, and it reports no per-digit analysis of which sums fail.
- The paper says the ability of models trained with index hints to generalize is sensitive to the particular random initialization, citing the variance [[zhou2023what]] observes across seeds, from near-perfect accuracy on 100-digit addition to 0% at 90 digits (Section 3.1). What the paper says of its own runs is that its training pipeline produces fairly consistent results, so it reports the mean over three runs rather than a best-of-ten scheme (Section 3); it reports no seed variance for the 120-digit models.
- The optimizer and the initialization are reported in the paper's default-hyperparameter table for its experiments, AdamW and Deepnorm (Appendix A.8, Table 5), so they are not listed as unreported; what the paper does not report for the 120-digit models is the training procedure behind them.