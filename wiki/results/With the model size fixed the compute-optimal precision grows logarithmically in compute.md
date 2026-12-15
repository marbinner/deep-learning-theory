---
type: result
summary: With the model size fixed and the budget split between data and precision, the precision that minimizes the fitted loss grows as the logarithm of the budget.
rigor: heuristic
provenance: published
source: "[[kumar2024scaling]]"
locator: "Section 4.3.3; Appendix E.2.2, Eq. (23)"
assumes: ["[[Dolma]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[A fixed model size trained at a fixed compute budget]]"]
architectures: ["[[Transformers]]"]
uses: ["[[Reduced weight precision lowers the loss as if the parameter count were smaller]]", "[[Precision-effective parameter count]]", "[[Compute-optimal precision]]"]
quantity: ["[[Compute-optimal precision]]"]
about: ["[[Scaling laws for precision]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the number of parameters $p$ be fixed in advance and the training compute budget $C = \frac{6}{16} p n P$ be spent on the number of tokens $n$ and the common precision $P$ together, as in a family of models of several sizes trained on similar data. The [[Compute-optimal precision]] then grows with the budget as

$$P^\star \propto \log C,$$

and since the source shows that $\log C$ grows in proportion to $\log n$ at a fixed model size, it also grows as $P^\star \propto \log(n/p)$: the more a model of a given size is trained, the higher the precision at which it should be trained. Models of different sizes therefore should not necessarily be trained in the same precision, and a model trained far past the compute-optimal number of tokens should be trained in a higher precision than one trained near it.

```quote
A common use case in practice is to train a suite of models of various sizes on similar data. The Llama-3 and Gemma-2 series (Dubey et al., 2024; Team et al., 2024) are examples. In this setting, $N$ is fixed in advance and only $D,P$ are jointly optimized. Surprisingly, our scaling laws predict that models of differing sizes should not necessarily be trained in the same precision, and that compute-optimal precision scales as $P^{*}(C)\propto\log C$. Since $N$ is held constant and we show in Appendix E that $\log C\approx\log D$ in proportion, we can write $P^{*}(C)\propto\log(D/N)$.
```

> [!notation]
> - $\bar{\gamma}$ — the fitted sensitivity of the loss to a common precision of the weights, the activations and the key-value cache.
> - $u(P)$ — the factor by which the parameter term of the loss is multiplied when the three parts share the precision $P$.

## Derivation

With $p$ fixed, substituting $n = C/(pP)$ into the fitted law gives $R = A_{\mathrm{p}} p^{-\alpha} u(P) + A_{\mathrm{n}} C^{-\beta} p^{\beta} P^{\beta}$, in which $p$ is a constant. The derivative in $P$ vanishes when

$$u'(P) A_{\mathrm{p}} p^{-\alpha} + \beta A_{\mathrm{n}} C^{-\beta} p^{\beta} P^{\beta-1} = 0,$$

and taking logarithms of the two terms gives, up to constants that do not involve $C$ or $P$,

$$-(3\alpha+1)\log\left(1-\mathrm{e}^{-P/\bar{\gamma}}\right) - \frac{P}{\bar{\gamma}} \approx -\beta \log C,$$

the source's Eq. (23) in Appendix E.2.2. The dominant balance at large $C$ is $P^\star \sim \beta \bar{\gamma} \log C$: the precision term grows linearly in $P$ on the left and the budget enters only through the logarithm on the right, so the precision that balances them grows logarithmically. The source verifies the balance numerically and notes that the number of tokens then falls as $C/(p P^\star)$, which is proportional to $C/\log C$ (Appendix E.2.2).

## Remarks

- The source notes that the result is about a fixed model size, and says that a suite of models of differing sizes should not necessarily be trained in the same precision (Section 4.3.3). Its Figure 6 marks the predicted compute-optimal precision of the 8, 70 and 405 billion parameter Llama-3 models at each budget, which rises with the data when the model size is held fixed.
- The source gives the intuition that precision acts as a lever to bring a highly overtrained model closer to the compute-optimal ratio of tokens to effective parameters: at a fixed model size, lowering the precision lowers the effective parameter count and so raises the tokens per effective parameter (Section 4.3.3).
- The source notes that the cost of a forward pass is proportional to $pP$, so that a model of twice the parameters at half the precision costs the same per forward pass and has a higher effective parameter count; it reaches a lower loss on the same data at the same training and inference cost (Section 4.3.3).
- The result is derived from the fitted law and inherits its conditions; the source calls its trends suggestive rather than prescriptive and does not test the prediction at a larger scale (Section 6).
