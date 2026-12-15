---
type: definition
kind: quantity
summary: The bit precision that minimizes the loss of a model when the training compute budget is fixed and the parameter count and the number of tokens are chosen with it.
source: "[[kumar2024scaling]]"
locator: "Section 4.3 and Section 4.3.2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

**Compute-optimal precision** is the common bit precision $P$ of the weights, the activations and the key-value cache that minimizes the loss of a model when the training compute budget is fixed and the parameter count $p$ and the number of training tokens $n$ are chosen together with it, under the cost model

$$C = \frac{6}{16} \, p \, n \, P$$

FLOPs, which is the usual $6 p n$ of a training run scaled by the precision relative to 16 bits. It is the precision of the allocation that spends a fixed budget best, not the precision of any one run: a model trained at a higher or a lower precision than it could reach a lower loss at the same budget by trading precision against parameters and tokens. The source writes it `P^{*}` and computes it from the fitted loss law of [[kumar2024scaling]], first over all three of $p$, $n$ and $P$, and then with the parameter count held fixed.

```quote
Jointly minimizing $L(N,D,P)$ with $C\propto NDP$. This is the setting of pretraining without constraints on $N,D,P$ except for a fixed compute budget. Solving this joint minimization problem gives an implicit equation for $P^{*}(C)$.
```

> [!notation]
> - $P$ — the common bit precision of the weights, the activations and the key-value cache of a training run.
> - $C$ — the training compute budget, in FLOPs.

## Remarks

- The cost model is the source's generalization of the $6 p n$ FLOPs of [[hoffmann2022training]]: it takes the compute of a training run to be linear in the precision, and the source says the gain in practice is less than that factor because of systems overhead (Section 4.3, Section 6).
- The source fits the law on runs with integer quantization and checks the prediction on floating-point runs from FP4 to FP32 and from 220 million to 1.6 billion parameters, where the qualitative trend matches and the optimum is near the predicted one (Section 4.3.2, Figure 6).
- A compute-optimal precision is defined only relative to a cost model and a loss law; the source says the numerical value it finds depends on the fitted constants, which it does not expect to transfer (Section 2.2, Appendix K).
