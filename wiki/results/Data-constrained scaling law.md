---
type: result
summary: The test loss of a language model trained on repeated data is fitted by the law of Hoffmann et al. with effective data and parameter counts that saturate, with half-lives of about 15.4 repetitions of the data and 5.3 of the parameters.
rigor: empirical
provenance: published
source: "[[muennighoff2023scaling]]"
locator: "Section 3.1, Eqs. (5) and (6), and Appendix A, Eqs. (14) and (17); Table 1"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule]]"]
architectures: ["[[Transformers]]"]
unreported: ["initialization"]
shows: ["[[Neural scaling laws]]"]
review: draft
---

With [[C4]], [[Next-token prediction on text|next-token prediction on text]], the [[cross-entropy of the next token]] and [[Adam with a cosine learning rate schedule|Adam with a cosine schedule]], for transformer language models, the test loss $R$ of a model with $p$ parameters trained for $E$ epochs on $U$ unique tokens is fitted by

$$R = \frac{521}{p'^{0.35}} + \frac{1488}{D'^{0.35}} + R_{\mathrm{irr}},$$

where $p'$ is the [[Effective parameter count|effective parameter count]] and $D'$ the [[Effective data size|effective data size]], with fitted half-lives of $5.3$ repetitions for the parameters and $15.4$ for the data, and $R_{\mathrm{irr}} = 1.87$. At one epoch and with no excess parameters it is the law of [[hoffmann2022training]], $R = 521/p^{0.35} + 1488/U^{0.35} + R_{\mathrm{irr}}$. Over the 182 runs it was fitted to, its $R^2$ against the measured test loss is 0.77, where the same form with $D' = D$ and $p' = p$ — that is, with repeated tokens and excess parameters counted as fresh — has 0.45.

```quote
Nevertheless, we are able to get a fairly stable fit resulting in $R_{N}^{*}=5.309743$ and $R_{D}^{*}=15.387756$. [...] Inserting these learned parameters and the parameters from Appendix B, and simplifying Equation 15 yields the precise formulation we use to predict loss ($L$) given unique tokens ($U_{N}$), parameter repetitions ($R_{N}$) and data repetitions ($R_{D}$): $\displaystyle L(U_{D},R_{N},R_{D})=$ $\displaystyle\frac{521}{(U_{N}+5.3\cdot U_{N}(1-e^{\frac{-R_{N}}{5.3}}))^{0.35}}+\frac{1488}{(U_{D}+15.4\cdot U_{D}(1-e^{\frac{-R_{D}}{15.4}}))^{0.35}}+1.87$ $\displaystyle\text{ where }U_{N}=U_{D}\cdot 0.051$
```

```figure
id: data-constrained-scaling-law
title: Fitted test loss of a language model against the number of epochs *E* over a corpus of fixed size
about: The law that Muennighoff and coauthors fit to 182 training runs on C4 (Section 3.1 and Appendix A, Eq. (17)): R = 521/p′^0.35 + 1488/D′^0.35 + 1.87, with the effective data size D′ = U + 15.4 U (1 − exp(−(E − 1)/15.4)) for a corpus of U unique tokens passed over E times, and the effective parameter count p′ = p_sup + 5.3 p_sup (1 − exp(−max(p/p_sup − 1, 0)/5.3)), where p_sup is the smaller of p and the count 0.051 U that is compute-optimal for U tokens. The coloured curve is the law; the grey curve is the same law with every repeated token counted as fresh, D′ = E U, the form that the decay improves on. Both are fitted formulas, not simulations. E runs from 1 to 1000 on a logarithmic axis, and the horizontal line is the irreducible loss 1.87.
x: epochs *E* | 1 .. 1000 | log
y: test loss *R* | 1.8 .. 4.6
control: lu | unique tokens, log₁₀ *U* | 8, 9, 10, 11 | 9
control: lp | parameters, log₁₀ *p* | 7, 8, 9, 10 | 8
let: u = 10^lu
let: p = 10^lp
let: sup = min(p, 0.051 * u)
let: pe = sup + 5.3 * sup * (1 - exp(-max(p/sup - 1, 0)/5.3))
series: the fitted law | 521/pe^0.35 + 1488/(u + 15.4*u*(1 - exp(-(x - 1)/15.4)))^0.35 + 1.87
series: every token counted as fresh | 521/pe^0.35 + 1488/(x*u)^0.35 + 1.87 | grey
rule: y = 1.87 | irreducible loss
```


> [!notation]
> - $R_{\mathrm{irr}}$ — the irreducible loss: the value that the fitted law approaches as both effective sizes grow without bound.

## Method

The law is fitted to 182 training runs of transformer language models with the GPT-2 architecture and tokenizer, from 7 million to 9 billion parameters, for 1 to 500 epochs, on subsets of C4; the whole body of experiments is more than 400 runs of up to 900 billion tokens and up to 1500 epochs. The loss is the cross-entropy on a held-out test set, not on the training data, because repeated data drives the training loss far below the test loss (Section 4 and Appendix H).

The exponents of the two terms are not fitted to these runs. The paper fits them, tied equal to each other, to the C4 runs of [[hoffmann2022training]], which gives $0.3527$, because that paper finds that compute is split equally between parameters and data on C4 (Appendix B). The two half-lives are then fitted by minimising a Huber loss on the logarithm of the predicted and the measured loss with LBFGS, from a grid of starting values, with the runs in which excess parameters or epochs raise the loss removed as outliers (Appendix A).

The comparison with the form without decay is Table 1: with no decay the $R^2$ is 0.45, decaying only the parameters 0.45, decaying only the data 0.74, and the form above 0.77. The paper says that decaying both terms is what the data require.

## Remarks

- The fitted form cannot express a loss that rises with more epochs or more parameters: it assumes that both only plateau. The paper reports that in its own runs excess parameters do raise the loss, attributes that to hyperparameters and to the absence of explicit regularization, and reports epoch-wise double descent in the runs it removed from the fit (Section 5, Appendices D and F).
- The law underestimates the final loss of models that fail midway through training, such as those trained for 44 epochs (Section 6).
- The source writes the loss as `L`, the number of parameters as `N`, the unique tokens as `U_D`, the parameter repetitions as `R_N` and the data repetitions as `R_D`; its `R_D` is this note's $E-1$ and its `U_D` is this note's $U$. Its exponents are both `0.3527` and are written as `0.35` in its Eq. (17), which this note follows.
