---
type: result
summary: "Dropout has two regularization effects: an explicit one that changes the expected training objective, and an implicit one from the noise of the update, shown by averaging k dropout samples per update and adding the noise back."
rigor: empirical
provenance: published
source: "[[wei2020implicit]]"
locator: "Section 3, Figures 1 and 2"
assumes: ["[[Dropout (definition)]]"]
unreported: [target, initialization]
shows: []
uses: []
architectures: ["[[Recurrent networks]]"]
review: draft
---

Training with node dropout changes the training objective in two ways at once. The first is explicit: the expected training objective with dropout, averaged over the dropout noise and over the training examples, differs from the objective without dropout, and the difference is the explicit regularizer, $R_{\mathrm{drop}}(F) = L_{\mathrm{drop}}(F) - L(F)$ (Section 3). The second is implicit: the optimizer samples one noise per update, so the update is noisy in a way that the objective does not show.

The source separates the two by averaging the loss over $k$ samples of the dropout noise per update, `Dropout_k`, which leaves the expected objective unchanged but reduces the gradient covariance by a factor of $k$ (Section 3, Algorithm 1). The measurements are:

- If there were no implicit regularization from the stochasticity of dropout, `Dropout_k` would have test performance similar to `Dropout_1`. It does not: validation perplexity degrades sharply as $k$ grows on Penn Treebank and WikiText-2 with LSTMs, although the expected objective is the same (Section 3, Figure 1).
- Adding noise back with the covariance that brings the update to that of the single-sample gradient fluctuation recovers the performance of standard dropout for $k = 4$ (Section 3.1, Figure 2); injecting the analytic noise $\xi_{\mathrm{approx}}$ of its Eq. (4.6) does the same for $k = 2, 4, 8$ (Section 5.1, Figure 4).
- The two effects can be replaced by the analytic regularizers written down without sampling: the explicit regularizer of Eq. (4.4) outperforms `Dropout_32` but not `Dropout_1`, and the noise injection matches `Dropout_1` for $k = 2, 4, 8$ (Section 5.1, Figures 3 and 4).

```quote
This work demonstrates that dropout introduces two distinct but entangled regularization effects: an explicit effect (also studied in prior work) which occurs since dropout modifies the expected training objective, and, perhaps surprisingly, an additional implicit effect from the stochasticity in the dropout training update. [...] If there were no implicit regularization from the stochasticity of dropout, then we would expect [...] to have similar test performance to [...], which is equivalent to standard dropout. [...] We demonstrate that the stochasticity from sampling [...] provides an implicit regularization effect which contributes to the test-time effectiveness of dropout. [...] We verify this constructively by adding noise to the [...] updates in order to recover the performance of standard dropout. [...] In Figure 2, we verify that this correction procedure recovers the test performance of [...]. [...] [...] optimize the same expected objective, so the change in algorithm must be the cause of these performance discrepancies.
```

> [!notation]
> - $F$ — the output of the network as a function of its weights $W$, the quantity the loss is applied to, as declared in [[wei2020implicit]].
> - $R_{\mathrm{drop}}(F)$ — the explicit regularizer: the expected training objective with dropout minus the objective without it (Section 3).
> - $L_{\mathrm{drop}}(F)$ — the expected training objective with dropout, the expectation over the training examples of the loss averaged over the dropout noise of one example (Section 3, Eq. 3.1); the population loss without dropout the source writes `L(F)`, which this wiki reserves for the depth.
> - $\xi_{\mathrm{drop}}$, $\xi_{\mathrm{approx}}$ — the fluctuation of the stochastic dropout gradient around its mean and its analytic approximation (Sections 3.1 and 4.2, Eqs. 4.5–4.6). The source writes the noise of one example with the Greek letter that this wiki reserves for the learning rate.

`Dropout_k` is the training rule that averages the loss over $k$ samples of the dropout noise per update (Algorithm 1), where $k$ is a count; `Dropout_1` is standard dropout.

## Method

The source runs the measurements in Sections 3 and 5: LSTMs trained on Penn Treebank and WikiText-2 with node dropout, `Dropout_k` for various $k$ (Figure 1), noise injected into `Dropout_k` updates (Figure 2), and the analytic explicit regularizer and noise of Section 4 trained in place of dropout (Figures 3–5). The regularization coefficients are the ones suggested in Section 4, matched to the dropout strength, without tuning.

## Remarks

- The split is measured, not proved: the claim that the explicit regularizer and the implicit noise together account for dropout's benefit rests on the perplexity curves of Figures 3–5, and the analytic regularizers cost around three times the runtime of dropout (Section 5).
- The importance of the implicit effect depends on the data set size: for Transformer-XL and QRNN on WikiText-103 the implicit regularization effect disappears, while for Transformer-XL at one fifth of the data there is still an effect, though a less crucial one (Table 2).
- The explicit effect is a difference of expected objectives; the implicit effect is a property of the update, and the source reports that the analytic explicit regularizer alone does not match standard dropout because it is missing the implicit effect. The statement of the page, [[The quadratic approximation of the dropout penalty of a generalized linear model is an adaptive L2 penalty]], is about the explicit effect only.