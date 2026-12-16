---
type: result
summary: "In small transformers trained on three-digit addition, balancing the training data so that examples with 0, 1, 2 and 3 carry-on operations occur equally often raises accuracy over uniform sampling."
rigor: empirical
provenance: published
source: "[[lee2023teaching]]"
locator: "Section 3, Figure 2; Appendix C.1.1, Table 10"
about: ["[[Learning a rare pattern or its examples]]"]
assumes: ["[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Decimal addition task]]", "[[AdamW]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
review: draft
---

On the [[decimal addition task|three-digit decimal addition task]], [[lee2023teaching]] train a small decoder-only transformer from random initialization on balanced digits and balanced carry-ons and compare the data-sampling methods of Figure 2: uniform random sampling of operands, balanced digits, and balanced carry-ons. Under uniform sampling the training data are skewed in both the number of digits and the number of carry-on operations — one or two carry-ons are more likely than zero or three — while balanced carry sampling ensures an equal distribution of examples with zero, one, two and three carry-on operations, about 2,500 examples of each in the 10,000-example training set (Section 3; Appendix C.1.1 of [[lee2023teaching]]). Accuracy on held-out three-digit additions improves across the board with the balanced data compared to random sampling, and random sampling performs poorly even on two-digit addition, which the source conjectures is because the model has not seen enough of those examples.

```quote
When sampling operands for $n$-digit addition uniformly at random between $1$ to $10^{n}-1$, the dataset becomes highly skewed [...] Additionally, $1$ or $2$ carry-on operations are more likely to occur than $0$ or $3$. To address this imbalance, we employ a structured sampling approach. Specifically, we aim to (i) balance digits by assigning higher weights to lower-digit numbers during the sampling process as in Nogueira et al. (2021) and (ii) balance carry-ons by ensuring an equal distribution of examples with $0,1,\ldots,n$ carry-on operations. [...] Figure 2 reveals the importance of “balancing”. We observe improvements in accuracy across the board while using Balanced data when compared to random sampling. Further, random sampling performs relatively poorly even for the simple task of $2-$digit addition. We conjecture that this is due to the fact that the model has not seen enough of these examples.
```

## Method

Empirical. [[lee2023teaching]] train NanoGPT, a decoder-only transformer with six attention layers, six heads and embedding dimension 384 (about 10.6 million parameters), from random initialization with character-level tokenization and absolute position encoding, using the conventional next-token prediction objective (Section 3). The NanoGPT experiments in the plain and reverse formats use AdamW with learning rate 0.001, betas (0.9, 0.99), 5,000 iterations, 100 warmup iterations, weight decay 0.1 and dropout 0.2 (Appendix C.3, Table 13); the scratchpad experiments use 50,000 iterations and no warmup. The 10,000-example balanced 3-digit addition training set includes all 100 one-digit additions, 900 two-digit additions and 9,000 three-digit additions, with rejection sampling to give equal numbers of 0, 1, 2 and 3 carry-on operations (Appendix C.1.1). The test set is 10,000 uniformly sampled addition examples not used in training (Appendix C.1.1). Figure 2 reports accuracy for the random, balanced-digit and balanced-carry sampling schemes, with both operands and the output zero-padded to three and four digits respectively (Section 3, Figure 2 caption; Table 10).

## Remarks

- The comparison changes the distribution of carry-on counts in a fixed-size training set; it is evidence that the presence and balance of rare patterns in the training data matter, not that adding repetitions of one rare pattern helps. The source does not report a threshold in the number of distinct examples at which generalization begins.
- The statement is limited to 3-digit decimal addition and one small transformer; the source reports the improvements in Figure 2 and Table 10 rather than as per-setting numbers in the running text.
- The paper reports training from random initialization but not the details of the initialization distribution; the optimizer and hyperparameters are reported in Appendix C.3, Table 13.
