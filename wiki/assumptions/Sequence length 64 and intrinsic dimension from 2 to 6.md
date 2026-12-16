---
type: assumption
summary: "In the pairwise retrieval experiment of InfoFlow, sequences have length 64, token dimension 4, and intrinsic dimension from 2 to 6."
axis: regime
source: "[[yu2026infoflow]]"
locator: "Appendix C.4, Target"
review: draft
---

In the experiment of [[yu2026infoflow]] on the [[Pairwise retrieval target]], the sequence length is $T=64$, the token dimension is $d=4$, and the intrinsic dimension takes the values $D\in\{2,3,4,5,6\}$.

```quote
We consider intrinsic dimensions $D\in\{2,3,4,5,6\}$ with
sequence length $T=64$ and token dimension $d=4$.
```

> [!notation]
> - $T$ — the length of the input sequence; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $D$ — the intrinsic dimension of the target: the number of matrices in the sum defining the pairwise retrieval target.

## Remarks

- The training set has $n=36{,}000$ independent samples and the validation set has $4{,}000$ samples (Appendix C.4, Training); the sequence length and token dimension are reported in the target section.
- The source varies $D$ and the head configuration while holding $T=64$ and $d=4$ fixed.
