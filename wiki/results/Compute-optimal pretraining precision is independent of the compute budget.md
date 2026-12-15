---
type: result
summary: With the compute budget spent on parameters, tokens and precision together, the first-order conditions reduce to an equation in the precision alone, so the optimal precision is about 7 or 8 bits at every budget.
rigor: heuristic
provenance: published
source: "[[kumar2024scaling]]"
locator: "Section 4.3.2, Eq. (7); Appendix E.2.3"
assumes: ["[[Dolma]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[A fixed training compute budget]]"]
architectures: ["[[Transformers]]"]
uses: ["[[Reduced weight precision lowers the loss as if the parameter count were smaller]]", "[[Precision-effective parameter count]]", "[[Compute-optimal precision]]"]
quantity: ["[[Compute-optimal precision]]"]
about: ["[[Scaling laws for precision]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the loss be the fitted law of [[Reduced weight precision lowers the loss as if the parameter count were smaller]] with all three parts of the model at the common precision $P$, so that the parameter term is multiplied by $u(P) = [1-\exp(-P/\bar\gamma)]^{-3\alpha}$, and let the training compute budget $C = \frac{6}{16} p n P$ be fixed. The first-order conditions of the loss in the parameter count, the number of tokens and the precision reduce to a single equation in $P$ and the fitted constants, in which neither $p$, $n$ nor $C$ appears. The [[Compute-optimal precision]] is therefore independent of the compute budget: at every budget the allocation keeps the same precision and scales the parameter count and the number of tokens with the budget, as $p \propto C^{\beta/(\alpha+\beta)}$ and $n \propto C^{\alpha/(\alpha+\beta)}$ up to the factors that the precision contributes. With the constants fitted on integer-type quantization the solution is about 7 or 8 bits, so the source reads the result as saying that training in 16 bits may be suboptimal, and that the race to lower precision may have to stop before 4 bits, below which the model sizes needed to hold the loss grow by more than a factor of four.

```quote
Jointly minimizing $L(N,D,P)$ with $C\propto NDP$. This is the setting of pretraining without constraints on $N,D,P$ except for a fixed compute budget. Solving this joint minimization problem gives an implicit equation for $P^{*}(C)$. Denoting $u(P)=[1-e^{-P/\bar{\gamma}}]^{-3\alpha}$, we find (see Appendix E) that this equation takes the form $\displaystyle\frac{3\alpha}{\bar{\gamma}}\ u(P)^{\frac{3\alpha+1}{3\alpha}}e^{-P/\bar{\gamma}}=P^{-1}u(P)$ which reveals that in general the optimal pretraining precision is independent of compute budget. This suggests that compute-optimal precision should be held fixed to $P^{*}$ while $N,D$ are scaled according to Equation 6. We find this $P^{*}$ to be around 7-8 bits when fitting our scaling law on runs with quantization done to integer type.
```

> [!notation]
> - $\bar{\gamma}$ — the fitted sensitivity of the loss to a common precision of the weights, the activations and the key-value cache.
> - $u(P)$ — the factor by which the parameter term of the loss is multiplied when the three parts share the precision $P$.

## Derivation

Write the loss of the fitted law as $R = A_{\mathrm{p}} p^{-\alpha} u(P) + A_{\mathrm{n}} n^{-\beta}$ and substitute $n = C/(pP)$, which the fixed budget allows: $R = A_{\mathrm{p}} p^{-\alpha} u(P) + A_{\mathrm{n}} C^{-\beta} p^{\beta} P^{\beta}$. Setting the derivative in $p$ to zero gives $\alpha A_{\mathrm{p}} p^{-\alpha} u(P) = \beta A_{\mathrm{n}} C^{-\beta} p^{\beta} P^{\beta}$, and setting the derivative in $P$ to zero gives $-A_{\mathrm{p}} p^{-\alpha} u'(P) = \beta A_{\mathrm{n}} C^{-\beta} p^{\beta} P^{\beta-1}$. Dividing the second by the first and multiplying by $P$ leaves

$$\frac{P}{\alpha}\,\frac{u'(P)}{u(P)} = -1,$$

an equation in $P$ alone: the budget, the parameter count and the number of tokens have cancelled. The source writes the equation out for its $u(P)$ and solves it numerically (Section 4.3.2, Eq. (7); Appendix E.2.3).

## Remarks

- The source prints the equation twice, in its Eq. (7) and in Appendix E.2.3, Eq. (28), and the two printed forms differ in a factor of $\alpha$ and in how the power of $u(P)$ is grouped. Both contain no budget, which is what the result rests on; this note derives the condition in the general form $(P/\alpha)\, u'(P)/u(P) = -1$ and does not choose between the printed forms.
- The derivation is a consequence of the fitted functional form, not a theorem about training: the source says the implications of the form hold whatever the scale at which future experiments are done, while the numerical value of $P^\star$ depends on constants fitted on smaller, integer-type runs (Section 4.3.2, Appendix K).
- The allocation at fixed precision, in which the parameter count rises and the number of tokens falls as the precision falls, is the source's Equation 6; the source reads it as saying that at very low precision the effective parameter count vanishes, so that parameters should be increased before data (Section 4.3.1).
- The optimum of about 7-8 bits is for integer quantization; the source checks the trend on floating-point runs from FP4 to FP32, where the observed optimum is close to it, and says that a detailed floating-point analysis is left to future work (Section 4.3.2, Appendix N).
